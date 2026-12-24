//! Pages that need scripts, and pasted text. Every page and company here is made up.
use std::cell::RefCell;
use tracker_reading::{read, Draft, Failure, Fetched, News, Outside, Source};

const EMPTY: &str = r#"<html><head><title>Careers</title><script src="/app.js"></script></head><body><div id="root"></div><noscript>Please enable JavaScript to view this site and all of its many open positions here.</noscript></body></html>"#;

const RENDERED: &str = r#"<html><body><div id="root"><h1>Firmware Developer</h1>
  <script type="application/ld+json">{"@type":"JobPosting","title":"Firmware Developer","hiringOrganization":{"name":"Orbit Instruments"},"jobLocation":{"address":{"addressLocality":"Dresden"}}}</script>
  </div></body></html>"#;

/// A site whose downloaded page is `page`; rendering it in the hidden window gives `rendered`.
struct Site {
    page: &'static str,
    rendered: Result<&'static str, Failure>,
    rendered_urls: RefCell<Vec<String>>,
    fetched: RefCell<usize>,
}

impl Site {
    fn new(page: &'static str, rendered: Result<&'static str, Failure>) -> Self {
        Site { page, rendered, rendered_urls: RefCell::default(), fetched: RefCell::new(0) }
    }
}

impl Outside for Site {
    fn fetch(&self, _url: &str) -> Result<Fetched, Failure> {
        *self.fetched.borrow_mut() += 1;
        Ok(Fetched { url: "https://careers.example.com/jobs/77".into(), html: self.page.into() })
    }
    fn render(&self, url: &str) -> Result<String, Failure> {
        self.rendered_urls.borrow_mut().push(url.into());
        self.rendered.clone().map(String::from)
    }
}

fn link(site: &Site) -> Result<Draft, Failure> {
    read(Source::Link("https://careers.example.com/j/77".into()), site, &mut |_| {})
}

#[test]
fn a_page_that_is_empty_without_scripts_is_read_in_the_hidden_window() {
    let site = Site::new(EMPTY, Ok(RENDERED));
    let draft = link(&site).unwrap();
    // The page where the download ended up, after redirects.
    assert_eq!(*site.rendered_urls.borrow(), ["https://careers.example.com/jobs/77"]);
    assert_eq!(draft.job_title.as_deref(), Some("Firmware Developer"));
    assert_eq!((draft.company.as_deref(), draft.city.as_deref()), (Some("Orbit Instruments"), Some("Dresden")));
    assert_eq!(draft.link, "https://careers.example.com/j/77");
}

#[test]
fn a_page_with_text_of_its_own_is_not_rendered() {
    let words = "Wir suchen eine Person für unser Team in Dresden. ".repeat(40);
    let page: &'static str = Box::leak(format!("<html><body><h1>Firmware Developer</h1><p>{words}</p></body></html>").into_boxed_str());
    let site = Site::new(page, Err(Failure::Broken));
    assert!(link(&site).is_ok());
    assert!(site.rendered_urls.borrow().is_empty());
}

#[test]
fn a_hidden_window_that_fails_says_why() {
    for failure in [Failure::TooSlow, Failure::TooLarge, Failure::Broken] {
        assert_eq!(link(&Site::new(EMPTY, Err(failure.clone()))).unwrap_err(), failure);
    }
}

#[test]
fn pasted_text_goes_through_the_same_entrance_without_downloading() {
    let site = Site::new(EMPTY, Ok(RENDERED));
    let draft = read(Source::Text("Firmware Developer\nOrbit Instruments, Dresden".into()), &site, &mut |_| {}).unwrap();
    assert_eq!(draft.source, "text");
    assert_eq!(draft.link, "");
    assert_eq!((*site.fetched.borrow(), site.rendered_urls.borrow().len()), (0, 0));
}

#[test]
fn empty_pasted_text_is_refused() {
    let site = Site::new(EMPTY, Ok(RENDERED));
    let failure = read(Source::Text(" \n ".into()), &site, &mut |_| {}).unwrap_err();
    assert_eq!(failure, Failure::NoText);
    assert_eq!(failure.to_string(), "Paste the posting text first");
}

#[test]
fn the_news_says_each_stage_before_the_fields_found_in_it() {
    let site = Site::new(EMPTY, Ok(RENDERED));
    let mut heard = Vec::new();
    read(Source::Link("https://careers.example.com/j/77".into()), &site, &mut |news| {
        heard.push(match news {
            News::Stage(stage) => format!("stage {stage}"),
            News::Field(name, _) => name.to_string(),
        })
    })
    .unwrap();
    assert_eq!(heard, ["stage downloading", "stage rendering", "job_title", "company", "city"]);
}
