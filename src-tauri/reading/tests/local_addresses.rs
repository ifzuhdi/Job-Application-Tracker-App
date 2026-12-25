//! A posting link may only lead to the public web, never to this PC or its network.
use tracker_reading::{read, Failure, Fetched, Outside, Source, Web};

/// An outside that must never be reached.
struct Untouched;

impl Outside for Untouched {
    fn fetch(&self, url: &str) -> Result<Fetched, Failure> {
        panic!("{url} was downloaded");
    }
    fn render(&self, url: &str) -> Result<String, Failure> {
        panic!("{url} was opened");
    }
}

#[test]
fn links_to_this_pc_or_its_network_are_not_opened() {
    for link in [
        "http://localhost/job",
        "http://LOCALHOST.:8080/job",
        "http://tauri.localhost/index.html",
        "http://127.0.0.1:8765/job.html",
        "http://2130706433/",
        "http://0.0.0.0/",
        "http://10.0.0.5/",
        "http://172.16.0.1/",
        "http://192.168.1.1/",
        "http://169.254.169.254/",
        "http://100.64.0.1/",
        "http://[::1]/",
        "http://[::ffff:127.0.0.1]/",
        "http://[fd00::1]/",
        "http://[fe80::1]/",
    ] {
        let read = read(Source::Link(link.into()), &Untouched, &mut |_| {});
        assert_eq!(read, Err(Failure::Local), "{link}");
    }
}

#[test]
fn the_downloader_refuses_them_too() {
    for link in ["http://localhost:1/", "http://127.0.0.1:1/"] {
        assert_eq!(Web::default().fetch(link).map(|page| page.url), Err(Failure::Local), "{link}");
    }
}
