//! Downloading a page for real, with limits. Tests hand `read` a stand-in instead.

/// The most HTML the hidden window may hand back.
pub const MOST_RENDERED: usize = 5 * 1024 * 1024;

use crate::{address, Failure, Fetched};
use std::time::{Duration, Instant};

/// Larger pages are refused rather than read for minutes.
const MOST_BYTES: u64 = 5 * 1024 * 1024;
const MOST_TIME: Duration = Duration::from_secs(20);
const MOST_REDIRECTS: usize = 8;
/// Many job sites turn away anything that does not look like a browser.
const BROWSER: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

pub struct Web {
    agent: ureq::Agent,
}

impl Default for Web {
    fn default() -> Self {
        let agent = ureq::Agent::config_builder()
            // Followed by hand, so that every address on the way is checked.
            .max_redirects(0)
            .http_status_as_error(false)
            .user_agent(BROWSER)
            .build()
            .into();
        Web { agent }
    }
}

impl Web {
    /// Downloads a page; the app pairs this with its hidden window as the reading's outside.
    pub fn fetch(&self, url: &str) -> Result<Fetched, Failure> {
        let until = Instant::now() + MOST_TIME;
        let mut url = url.to_string();
        for _ in 0..=MOST_REDIRECTS {
            if !address::leads_public(&url) {
                return Err(Failure::Local);
            }
            let mut response = self
                .agent
                .get(&url)
                .config()
                .timeout_global(Some(until.saturating_duration_since(Instant::now())))
                .build()
                .header("Accept", "text/html,application/xhtml+xml;q=0.9,*/*;q=0.5")
                .header("Accept-Language", "de-DE,de;q=0.9,en;q=0.8")
                .call()
                .map_err(failure)?;
            match response.status().as_u16() {
                200..=299 => {}
                301 | 302 | 303 | 307 | 308 => {
                    let to = response.headers().get("location").and_then(|to| to.to_str().ok());
                    url = next_hop(&url, to.ok_or(Failure::Broken)?)?;
                    continue;
                }
                401 | 407 => return Err(Failure::Login),
                403 | 429 | 451 => return Err(Failure::Blocked),
                404 | 410 => return Err(Failure::Gone),
                _ => return Err(Failure::Broken),
            }
            if looks_like_login(&url) {
                return Err(Failure::Login);
            }
            let html = response.body_mut().with_config().limit(MOST_BYTES).lossy_utf8(true).read_to_string().map_err(failure)?;
            return Ok(Fetched { url, html });
        }
        Err(Failure::Broken)
    }
}

/// Where a redirect from `url` goes; `to` may be relative.
fn next_hop(url: &str, to: &str) -> Result<String, Failure> {
    let next = url::Url::parse(url).and_then(|url| url.join(to)).map_err(|_| Failure::Broken)?;
    if !matches!(next.scheme(), "http" | "https") {
        return Err(Failure::Broken);
    }
    Ok(next.into())
}

fn failure(error: ureq::Error) -> Failure {
    match error {
        ureq::Error::Timeout(_) => Failure::TooSlow,
        ureq::Error::BodyExceedsLimit(_) => Failure::TooLarge,
        _ => Failure::Broken,
    }
}

/// A redirect to a sign-in page means the posting is behind a login.
fn looks_like_login(url: &str) -> bool {
    let path = url.split_once("://").map_or(url, |(_, rest)| rest).to_lowercase();
    ["/login", "/signin", "/sign-in", "/anmelden", "/auth/", "/sso/"].iter().any(|part| path.contains(part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_redirect_keeps_to_web_links() {
        let from = "https://jobs.example.com/a/b?x=1";
        assert_eq!(next_hop(from, "c").as_deref(), Ok("https://jobs.example.com/a/c"));
        assert_eq!(next_hop(from, "/d").as_deref(), Ok("https://jobs.example.com/d"));
        assert_eq!(next_hop(from, "http://192.168.1.1/").as_deref(), Ok("http://192.168.1.1/"));
        assert_eq!(next_hop(from, "file:///c:/x"), Err(Failure::Broken));
    }
}
