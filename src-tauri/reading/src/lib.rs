//! Reading a job posting into a draft for the form. One entrance, [`read`]: it takes a link or
//! pasted text and returns what it found. The outside world (downloading a page) is handed to it,
//! so tests use saved pages. It never touches the store; the form saves as usual.

pub mod address;
pub mod model;
mod page;
pub mod runner;
mod sort;
mod web;

pub use web::{Web, MOST_RENDERED};

use serde::Serialize;
use std::fmt;

/// What to read.
pub enum Source {
    Link(String),
    Text(String),
}

/// A downloaded page.
#[derive(Debug, Clone)]
pub struct Fetched {
    /// Where the page ended up after redirects.
    pub url: String,
    pub html: String,
}

/// What reading needs from outside.
pub trait Outside {
    fn fetch(&self, url: &str) -> Result<Fetched, Failure>;
    /// The page as a browser shows it after its scripts ran, from a hidden window.
    fn render(&self, url: &str) -> Result<String, Failure>;
    /// Whether the model is on this PC, so sorting is only announced when it can happen.
    fn has_model(&self) -> bool {
        false
    }
    /// The model's answer, or `None` when the model is not on this PC after all.
    fn ask(&self, _question: &Question) -> Result<Option<String>, Failure> {
        Ok(None)
    }
}

/// What the model is asked: numbered lines of one posting, and the shape of its answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub system: &'static str,
    pub lines: String,
    pub schema: serde_json::Value,
}

/// Why a posting could not be read. Each says what to do next.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Failure {
    NotALink,
    /// The link leads to this PC or its network.
    Local,
    Blocked,
    Login,
    Gone,
    TooLarge,
    TooSlow,
    Broken,
    NoText,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        const NEXT: &str = "Your link is kept. Paste the posting text, or fill in the fields below yourself.";
        match self {
            Failure::NotALink => write!(f, "Enter the full link, starting with https://"),
            Failure::Local => write!(f, "This link leads to your own PC or network, so it was not opened. {NEXT}"),
            Failure::Blocked => write!(f, "The site may block apps or need a login. {NEXT}"),
            Failure::Login => write!(f, "The site wants you to log in first. {NEXT}"),
            Failure::Gone => write!(f, "This posting is no longer online. {NEXT}"),
            Failure::TooLarge => write!(f, "The page is too large to read. {NEXT}"),
            Failure::TooSlow => write!(f, "The site took too long to answer. {NEXT}"),
            Failure::Broken => write!(f, "The page could not be read. {NEXT}"),
            Failure::NoText => write!(f, "Paste the posting text first"),
        }
    }
}

/// The form's fields as found. `None` is "not in the posting". Dates are `YYYY-MM-DD`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Draft {
    pub link: String,
    /// The site's name, or "text" for pasted text.
    pub source: String,
    pub job_title: Option<String>,
    pub company: Option<String>,
    pub city: Option<String>,
    pub salary: Option<String>,
    pub currency: Option<String>,
    pub posted_date: Option<String>,
    pub deadline: Option<String>,
    pub profile: Option<String>,
    pub tasks: Option<String>,
    pub quals: Option<String>,
}

/// What reading has to say while it works, so the form can show it.
#[derive(Debug, Clone, PartialEq)]
pub enum News<'a> {
    /// `downloading`, `rendering` if the page needs a browser, and `sorting` while the model works.
    Stage(&'static str),
    /// A field by its form name, as soon as it is known.
    Field(&'static str, &'a str),
}

/// Reads a posting, telling `news` about each stage and each field found.
pub fn read(source: Source, outside: &dyn Outside, news: &mut dyn FnMut(News)) -> Result<Draft, Failure> {
    match source {
        Source::Link(typed) => {
            let link = web_link(&typed).ok_or(Failure::NotALink)?;
            if !address::named_public(&link) {
                return Err(Failure::Local);
            }
            news(News::Stage("downloading"));
            let fetched = outside.fetch(&link)?;
            let mut draft = Draft { source: host(&fetched.url).or_else(|| host(&link)).unwrap_or_default(), link, ..Draft::default() };
            page::declared(&fetched.html, &mut draft, &mut |name, value| news(News::Field(name, value)));
            let mut html = fetched.html;
            // A page that shows nothing without scripts is read again as a browser shows it.
            if draft.job_title.is_none() && page::words(&html) < page::FEW_WORDS {
                news(News::Stage("rendering"));
                html = outside.render(&fetched.url)?;
                page::declared(&html, &mut draft, &mut |name, value| news(News::Field(name, value)));
            }
            let title = draft.job_title.clone().or_else(|| page::heading(&html));
            sort::sort(page::lines(&html), title.as_deref(), &mut draft, outside, news);
            Ok(draft)
        }
        Source::Text(text) => {
            if text.trim().is_empty() {
                return Err(Failure::NoText);
            }
            let mut draft = Draft { source: "text".into(), ..Draft::default() };
            sort::sort(page::text_lines(&text), None, &mut draft, outside, news);
            Ok(draft)
        }
    }
}

/// A pasted `http` or `https` link with a host, trimmed; nothing else is ever fetched.
fn web_link(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let url = url::Url::parse(typed).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|h| !h.is_empty())).then(|| typed.to_string())
}

fn host(link: &str) -> Option<String> {
    Some(url::Url::parse(link).ok()?.host_str()?.trim_start_matches("www.").to_string())
}
