//! Whether a job being saved was applied to before: the same posting link, or the same
//! company and city with a very similar title. Rejected applications count too.

use crate::{Application, Fields, Result, Store};

/// Query parameters that only say where a click came from.
const TRACKING: [&str; 13] = [
    "gclid", "fbclid", "msclkid", "ref", "refid", "trk", "trkinfo", "trackingid", "source", "src", "mc_cid", "mc_eid",
    "originalsubdomain",
];
/// Legal endings of company names, dropped from the end before comparing.
const ENDINGS: [&str; 19] = [
    "gmbh", "ag", "se", "kg", "kgaa", "mbh", "co", "inc", "ltd", "llc", "plc", "ug", "ohg", "ev", "e", "v", "sa", "bv",
    "nv",
];

impl Store {
    /// Earlier applications that look like the same job, newest applied first. `except` is
    /// the job being edited.
    pub fn earlier(&self, fields: &Fields, except: Option<&str>) -> Result<Vec<String>> {
        let link = link_key(&fields.link);
        let company = company_key(&fields.company);
        let title = title_words(&fields.job_title);
        let city = fields.city.trim().to_lowercase();
        let same = |app: &Application| {
            let by_link = link.is_some() && link_key(&app.link) == link;
            let by_name = !company.is_empty()
                && company_key(&app.company) == company
                && app.city.trim().to_lowercase() == city
                && similar(&title_words(&app.job_title), &title);
            by_link || by_name
        };
        // The list is already newest applied first.
        Ok(self.list()?.into_iter().filter(|app| Some(app.id.as_str()) != except && same(app)).map(|app| app.id).collect())
    }
}

/// A link without its scheme, `www.`, fragment, trailing slash and tracking parameters.
fn link_key(link: &str) -> Option<String> {
    let link = link.trim();
    let rest = link.split_once("://").map_or(link, |(_, rest)| rest);
    let rest = rest.split('#').next().unwrap_or_default();
    let (address, query) = rest.split_once('?').unwrap_or((rest, ""));
    let (host, path) = address.split_once('/').unwrap_or((address, ""));
    let host = host.to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    if host.is_empty() {
        return None;
    }
    let mut kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            let name = pair.split('=').next().unwrap_or_default().to_lowercase();
            !name.is_empty() && !name.starts_with("utm_") && !TRACKING.contains(&name.as_str())
        })
        .collect();
    kept.sort_unstable();
    Some(format!("{host}/{}?{}", path.trim_end_matches('/'), kept.join("&")))
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

fn company_key(company: &str) -> String {
    let mut words = words(company);
    while words.len() > 1 && words.last().is_some_and(|w| ENDINGS.contains(&w.as_str())) {
        words.pop();
    }
    words.join(" ")
}

/// The title's words without a gender note such as "(m/w/d)" or "(all genders)".
fn title_words(title: &str) -> Vec<String> {
    let mut kept = String::new();
    let mut rest = title;
    while let Some(open) = rest.find('(') {
        let close = rest[open..].find(')').map(|at| open + at);
        let Some(close) = close else { break };
        let inside = rest[open + 1..close].to_lowercase();
        let gender = inside.contains("gender")
            || inside.chars().all(|c| "mwfdx/|, *".contains(c)) && inside.chars().any(char::is_alphabetic);
        kept.push_str(&rest[..open]);
        if !gender {
            kept.push_str(&rest[open..=close]);
        }
        rest = &rest[close + 1..];
    }
    kept.push_str(rest);
    words(&kept)
}

/// The same words in the same order, allowing one typo in a word of five letters or more.
fn similar(a: &[String], b: &[String]) -> bool {
    !a.is_empty()
        && a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| x == y || x.chars().count().min(y.chars().count()) >= 5 && distance(x, y) <= 1)
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let next = (last + usize::from(ca != *cb)).min(row[j] + 1).min(row[j + 1] + 1);
            last = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}
