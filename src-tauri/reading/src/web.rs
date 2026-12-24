//! Downloading a page for real, with limits. Tests hand `read` a stand-in instead.

/// The most HTML the hidden window may hand back.
pub const MOST_RENDERED: usize = 5 * 1024 * 1024;

use crate::{Failure, Fetched};
use std::time::Duration;
use ureq::ResponseExt;

/// Larger pages are refused rather than read for minutes.
const MOST_BYTES: u64 = 5 * 1024 * 1024;
const MOST_TIME: Duration = Duration::from_secs(20);
/// Many job sites turn away anything that does not look like a browser.
const BROWSER: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

pub struct Web {
    agent: ureq::Agent,
}

impl Default for Web {
    fn default() -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(MOST_TIME))
            .max_redirects(8)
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
        let mut response = self
            .agent
            .get(url)
            .header("Accept", "text/html,application/xhtml+xml;q=0.9,*/*;q=0.5")
            .header("Accept-Language", "de-DE,de;q=0.9,en;q=0.8")
            .call()
            .map_err(failure)?;
        let landed = response.get_uri().to_string();
        match response.status().as_u16() {
            200..=299 => {}
            401 | 407 => return Err(Failure::Login),
            403 | 429 | 451 => return Err(Failure::Blocked),
            404 | 410 => return Err(Failure::Gone),
            _ => return Err(Failure::Broken),
        }
        if looks_like_login(&landed) {
            return Err(Failure::Login);
        }
        let html = response.body_mut().with_config().limit(MOST_BYTES).lossy_utf8(true).read_to_string().map_err(failure)?;
        Ok(Fetched { url: landed, html })
    }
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
