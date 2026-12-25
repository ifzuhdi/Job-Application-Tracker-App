//! Downloading the model: asked once, resumed after a break, checked before it is used.
//! The "model" here is made-up bytes served from memory.
use std::cell::RefCell;
use std::io::{self, Read};

use tracker_reading::model::{self, ModelFile, Served, State};

fn bytes() -> Vec<u8> {
    b"made-up model bytes ".repeat(5000)
}

/// The checksum of `bytes()`, worked out with `sha256sum` outside the code.
const SHA: &str = "0d9c9f84d5e934087a8217328d9ae519d20f896823a706dc43d11c65cf77f60c";

fn file(sha: &'static str) -> ModelFile {
    ModelFile { name: "made-up.gguf", url: "https://models.example.com/made-up.gguf", size: 100_000, sha256: sha }
}

/// Serves `bytes` from the asked offset. It breaks after `break_after` bytes in one go,
/// ignores the offset when `ignores_ranges`, and notes each offset it was asked for.
struct Mirror {
    bytes: Vec<u8>,
    break_after: Option<usize>,
    ignores_ranges: bool,
    asked: RefCell<Vec<u64>>,
}

impl Mirror {
    fn new(bytes: Vec<u8>) -> Self {
        Mirror { bytes, break_after: None, ignores_ranges: false, asked: RefCell::default() }
    }
}

struct Breaking {
    rest: io::Cursor<Vec<u8>>,
    left: Option<usize>,
}

impl Read for Breaking {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let room = match self.left {
            Some(0) => return Err(io::Error::new(io::ErrorKind::ConnectionReset, "the line dropped")),
            Some(left) => left.min(buf.len()).min(4096),
            None => buf.len().min(4096),
        };
        let n = self.rest.read(&mut buf[..room])?;
        if let Some(left) = &mut self.left {
            *left -= n;
        }
        Ok(n)
    }
}

impl model::Mirror for Mirror {
    fn open(&self, url: &str, from: u64) -> Result<Served, model::Failure> {
        assert_eq!(url, "https://models.example.com/made-up.gguf");
        self.asked.borrow_mut().push(from);
        let start = if self.ignores_ranges { 0 } else { from };
        let rest = self.bytes[start as usize..].to_vec();
        Ok(Served { from: start, body: Box::new(Breaking { rest: io::Cursor::new(rest), left: self.break_after }) })
    }
}

fn get(dir: &std::path::Path, file: &ModelFile, mirror: &Mirror) -> (Result<std::path::PathBuf, model::Failure>, Vec<u64>) {
    let mut heard = Vec::new();
    let got = model::download(dir, file, mirror, &mut |done, total| {
        assert_eq!(total, 100_000);
        heard.push(done);
        true
    });
    (got, heard)
}

#[test]
fn a_missing_model_is_downloaded_with_progress_and_checked() {
    let dir = tempfile::tempdir().unwrap();
    let file = file(SHA);
    assert_eq!(model::state(dir.path(), &file), State::Missing);
    let (got, heard) = get(dir.path(), &file, &Mirror::new(bytes()));
    let path = got.unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), bytes());
    assert_eq!(path, dir.path().join("made-up.gguf"));
    assert_eq!(heard.last(), Some(&100_000));
    assert!(heard.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_eq!(model::state(dir.path(), &file), State::Ready(path));
}

#[test]
fn an_interrupted_download_carries_on_where_it_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let file = file(SHA);
    let mut mirror = Mirror::new(bytes());
    mirror.break_after = Some(40_000);
    let (got, _) = get(dir.path(), &file, &mirror);
    assert_eq!(got.unwrap_err(), model::Failure::Stopped { at: 40_000 });
    assert_eq!(model::state(dir.path(), &file), State::Partial(40_000));

    mirror.break_after = None;
    let (got, heard) = get(dir.path(), &file, &mirror);
    assert!(got.is_ok());
    assert_eq!(*mirror.asked.borrow(), [0, 40_000]);
    assert!(heard[0] > 40_000, "progress counts what was already there");
}

#[test]
fn a_mirror_that_starts_over_is_followed_without_doubling_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = file(SHA);
    let mut mirror = Mirror::new(bytes());
    mirror.break_after = Some(30_000);
    let _ = get(dir.path(), &file, &mirror);
    mirror.break_after = None;
    mirror.ignores_ranges = true;
    let (got, _) = get(dir.path(), &file, &mirror);
    let path = got.unwrap();
    assert_eq!(std::fs::read(path).unwrap(), bytes());
}

#[test]
fn a_damaged_download_is_thrown_away_and_not_used() {
    let dir = tempfile::tempdir().unwrap();
    let file = file(SHA);
    let mut damaged = bytes();
    damaged[50_000] ^= 1;
    let (got, _) = get(dir.path(), &file, &Mirror::new(damaged));
    assert_eq!(got.unwrap_err(), model::Failure::Damaged);
    assert_eq!(model::state(dir.path(), &file), State::Missing);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn stopping_keeps_what_was_downloaded() {
    let dir = tempfile::tempdir().unwrap();
    let file = file(SHA);
    let mut seen = 0;
    let got = model::download(dir.path(), &file, &Mirror::new(bytes()), &mut |done, _| {
        seen = done;
        done < 20_000
    });
    assert_eq!(got.unwrap_err(), model::Failure::Stopped { at: seen });
    assert_eq!(model::state(dir.path(), &file), State::Partial(seen));
}

#[test]
fn the_shipped_model_is_qwen3_4b_with_its_published_checksum() {
    let file = model::QWEN3_4B;
    assert_eq!(file.size, 2_497_280_256);
    assert_eq!(file.sha256, "7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5");
    assert!(file.url.starts_with("https://huggingface.co/Qwen/Qwen3-4B-GGUF/resolve/"));
}

/// A slow but steady server: the whole file takes longer than the idle limit, yet no read
/// ever waits that long. The download must finish instead of stopping part way.
#[test]
fn a_slow_steady_download_is_not_cut_off() {
    use std::io::Write;
    use std::net::TcpListener;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0; 1024];
        let _ = stream.read(&mut request);
        let body = bytes();
        write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
        for piece in body.chunks(10_000) {
            stream.write_all(piece).unwrap();
            stream.flush().unwrap();
            std::thread::sleep(Duration::from_millis(250));
        }
    });

    let url: &'static str = Box::leak(format!("http://127.0.0.1:{port}/made-up.gguf").into_boxed_str());
    let file = ModelFile { url, ..file(SHA) };
    let dir = tempfile::tempdir().unwrap();
    let web = model::Web::with_idle_limit(Duration::from_secs(1));
    let got = model::download(dir.path(), &file, &web, &mut |_, _| true);
    server.join().unwrap();
    assert!(got.is_ok(), "{got:?}");
}

#[test]
fn the_apps_model_is_asked_for_at_a_fixed_revision() {
    // A branch such as `main` can move to another file; a commit cannot.
    let url = model::QWEN3_4B.url;
    let revision = url.split("/resolve/").nth(1).and_then(|rest| rest.split('/').next()).unwrap_or_default();
    assert!(revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()), "{url}");
}
