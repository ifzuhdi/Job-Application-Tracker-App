//! Reads what was typed, and refuses what cannot be kept whole.

use chrono::NaiveDate;

use crate::{Error, Result};

/// Longest value each field takes, in characters.
pub const LIMITS: [(&str, usize); 6] =
    [("job_title", 500), ("company", 500), ("city", 500), ("link", 1000), ("notes", 5000), ("note", 1000)];

/// The trimmed text, unless it is over the limit of `field`. Nothing is ever cut.
pub(crate) fn text(field: &str, name: &str, typed: &str) -> Result<String> {
    let value = typed.trim();
    let limit = LIMITS.iter().find(|(f, _)| *f == field).map_or(usize::MAX, |(_, n)| *n);
    let length = value.chars().count();
    if length > limit {
        return Err(Error::refused(format!("Shorten the {name} to save: {length} of {limit} characters")));
    }
    Ok(value.to_string())
}

pub(crate) fn status(typed: &str) -> Result<&'static str> {
    crate::STATUSES
        .iter()
        .find(|(key, _)| *key == typed)
        .map(|(key, _)| *key)
        .ok_or_else(|| Error::refused("Unknown status"))
}

/// A link the browser can open. A link typed without `https://` gets it; anything
/// else, such as a file or a program, is refused.
pub(crate) fn web_link(link: &str) -> Result<String> {
    let refused = || Error::refused("The posting link is not a web address");
    let lower = link.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return Ok(link.to_string());
    }
    let host = link.split('/').next().unwrap_or_default();
    // A colon may only introduce a port number.
    let (name, port) = host.split_once(':').unwrap_or((host, "0"));
    let looks_like_a_site = name.contains('.')
        && !name.contains(['\\', ' '])
        && !name.starts_with('.')
        && !port.is_empty()
        && port.bytes().all(|b| b.is_ascii_digit());
    if looks_like_a_site {
        Ok(format!("https://{link}"))
    } else {
        Err(refused())
    }
}

/// A date as `YYYY-MM-DD`, or nothing for an empty field.
pub(crate) fn date(name: &str, typed: &str) -> Result<Option<String>> {
    let value = typed.trim();
    if value.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(value, "%d.%m.%Y")
        .or_else(|_| NaiveDate::parse_from_str(value, "%Y-%m-%d"))
        .ok()
        .filter(|date| (1900..=2999).contains(&chrono::Datelike::year(date)))
        .map(|date| Some(date.format("%Y-%m-%d").to_string()))
        .ok_or_else(|| Error::refused(format!("Enter the {name} as DD.MM.YYYY")))
}

/// A salary typed as `62000`, `62.000 €`, `62,000` or `2.500,50`.
pub(crate) fn salary(typed: &str) -> Result<Option<f64>> {
    let value: String = typed.chars().filter(|c| !c.is_whitespace() && *c != '€').collect();
    if value.is_empty() {
        return Ok(None);
    }
    // Thousands come in threes, after a first group of one to three.
    let grouped = |text: &str, sign| {
        let mut groups = text.split(sign);
        groups.next().is_some_and(|first| (1..=3).contains(&first.len())) && groups.all(|group| group.len() == 3)
    };
    // Three digits after a comma could be German decimals or English thousands. It is read only
    // where what comes before it makes that plain; otherwise ask.
    if let Some((start, rest)) = value.split_once(',') {
        let digits = !start.starts_with('0') && !start.is_empty() && start.bytes().all(|b| b.is_ascii_digit());
        let german = start.contains('.') && grouped(start, '.');
        if rest.len() == 3 && !digits && !german {
            return Err(salary_unreadable());
        }
    }
    // The German and the English way swap the two signs: with both, the later one marks the
    // decimals. A lone sign marks thousands where the digits come in threes.
    let plain = match (value.rfind(','), value.rfind('.')) {
        (Some(comma), Some(point)) if comma > point => value.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => value.replace(',', ""),
        (Some(_), None) if grouped(&value, ',') => value.replace(',', ""),
        (Some(_), None) => value.replace(',', "."),
        (None, Some(_)) if grouped(&value, '.') => value.replace('.', ""),
        _ => value.clone(),
    };
    plain
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n >= 0.0)
        .map(Some)
        .ok_or_else(salary_unreadable)
}

fn salary_unreadable() -> Error {
    Error::refused("Enter the salary as a number, such as 62000")
}
