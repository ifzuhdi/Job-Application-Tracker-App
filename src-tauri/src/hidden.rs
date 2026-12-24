//! What reading needs from outside, for real: the downloader, and a hidden window for pages
//! that show nothing without their scripts.
//!
//! The hidden window loads a remote site, so no capability covers it: it cannot call the app's
//! commands or reach its files. It follows only web links, opens no new windows, downloads
//! nothing, keeps no cookies afterwards, and is closed when done or after the time limit.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tracker_reading::{Failure, Fetched, Outside, Web, MOST_RENDERED};

/// How long a page may take to load in the hidden window.
const MOST_LOADING: Duration = Duration::from_secs(20);
/// Time for the page's scripts to put the posting on screen after loading.
const SETTLING: Duration = Duration::from_millis(2500);

static NEXT: AtomicUsize = AtomicUsize::new(1);

pub struct Reader {
    pub web: Web,
    pub app: AppHandle,
    /// The model runner, when both it and a checked model are on this PC.
    pub runner: Option<tracker_reading::runner::Runner>,
}

/// How long printing the page to a PDF may take.
const MOST_PRINTING: Duration = Duration::from_secs(30);

/// Closes the hidden window however rendering ends.
struct Closing(WebviewWindow);

impl Drop for Closing {
    fn drop(&mut self) {
        let _ = self.0.destroy();
    }
}

impl Outside for Reader {
    fn fetch(&self, url: &str) -> Result<Fetched, Failure> {
        self.web.fetch(url)
    }

    fn has_model(&self) -> bool {
        self.runner.is_some()
    }

    fn ask(&self, question: &tracker_reading::Question) -> Result<Option<String>, Failure> {
        match &self.runner {
            Some(runner) => runner.ask(question).map(Some),
            None => Ok(None),
        }
    }

    fn render(&self, url: &str) -> Result<String, Failure> {
        let window = loaded(&self.app, url)?;
        let (sent, got) = mpsc::channel();
        window
            .0
            .eval_with_callback("document.documentElement.outerHTML", move |json| {
                let _ = sent.send(json);
            })
            .map_err(|_| Failure::Broken)?;
        let json = got.recv_timeout(Duration::from_secs(10)).map_err(|_| Failure::TooSlow)?;
        if json.len() > MOST_RENDERED * 2 {
            return Err(Failure::TooLarge);
        }
        let html: String = serde_json::from_str(&json).map_err(|_| Failure::Broken)?;
        if html.len() > MOST_RENDERED {
            return Err(Failure::TooLarge);
        }
        Ok(html)
    }
}

/// Opens `url` in a hidden window with the limits above and waits until its scripts have had
/// time to put the posting on screen.
fn loaded(app: &AppHandle, url: &str) -> Result<Closing, Failure> {
    let address: tauri::Url = url.parse().map_err(|_| Failure::Broken)?;
    if !matches!(address.scheme(), "http" | "https") {
        return Err(Failure::NotALink);
    }
    let (loaded, has_loaded) = mpsc::channel();
    let label = format!("reader-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::External(address))
        .title("Reading a posting")
        .visible(false)
        .focused(false)
        .skip_taskbar(true)
        .incognito(true)
        .on_navigation(|to| matches!(to.scheme(), "http" | "https"))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|_, _| false)
        .on_page_load(move |_, page| {
            if page.event() == PageLoadEvent::Finished {
                let _ = loaded.send(());
            }
        })
        .build()
        .map_err(|_| Failure::Broken)?;
    let window = Closing(window);
    has_loaded.recv_timeout(MOST_LOADING).map_err(|_| Failure::TooSlow)?;
    std::thread::sleep(SETTLING);
    Ok(window)
}

/// Prints the page at `url` to a PDF at `to`, with WebView2's own printing: nothing to install.
pub fn print(app: &AppHandle, url: &str, to: &Path) -> Result<(), Failure> {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_7;
    use webview2_com::PrintToPdfCompletedHandler;
    use windows_core::{Interface, HSTRING, PCWSTR};

    let window = loaded(app, url)?;
    let target = HSTRING::from(to.as_os_str());
    let (done, finished) = mpsc::channel();
    window
        .0
        .with_webview(move |view| {
            let failed = done.clone();
            let started = (|| -> windows_core::Result<()> {
                // SAFETY: called on the window's own thread, which with_webview runs this on.
                unsafe {
                    let core: ICoreWebView2_7 = view.controller().CoreWebView2()?.cast()?;
                    let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, printed| {
                        let _ = done.send(result.is_ok() && printed);
                        Ok(())
                    }));
                    core.PrintToPdf(PCWSTR(target.as_ptr()), None, &handler)
                }
            })();
            if started.is_err() {
                let _ = failed.send(false);
            }
        })
        .map_err(|_| Failure::Broken)?;
    match finished.recv_timeout(MOST_PRINTING) {
        Ok(true) if to.is_file() => Ok(()),
        Ok(_) => Err(Failure::Broken),
        Err(_) => Err(Failure::TooSlow),
    }
}
