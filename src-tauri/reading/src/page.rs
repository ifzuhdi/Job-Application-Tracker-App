//! The job data a page declares about itself: schema.org `JobPosting` in JSON-LD.

use crate::Draft;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

static BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<script[^>]*type\s*=\s*["']?application/ld\+json["']?[^>]*>(.*?)</script>"#).unwrap());

/// Fills `draft` from the first `JobPosting` on the page, telling `found` about each field.
pub(crate) fn declared(html: &str, draft: &mut Draft, found: &mut dyn FnMut(&'static str, &str)) {
    let declared = BLOCK.captures_iter(html).filter_map(|block| parse(&block[1])).find_map(|data| posting(&data).cloned());
    let Some(job) = declared.or_else(|| microdata(html)) else {
        return;
    };
    let mut set = |name: &'static str, slot: &mut Option<String>, value: Option<String>| {
        if let Some(value) = value.filter(|v| !v.is_empty()) {
            found(name, &value);
            *slot = Some(value);
        }
    };
    set("job_title", &mut draft.job_title, text(&job["title"]));
    set("company", &mut draft.company, company(&job["hiringOrganization"]));
    set("city", &mut draft.city, city(&job));
    let (salary, currency) = salary(&job["baseSalary"]);
    let has_salary = salary.is_some();
    set("salary", &mut draft.salary, salary);
    set("currency", &mut draft.currency, currency.filter(|_| has_salary));
    set("posted_date", &mut draft.posted_date, date(&job["datePosted"]));
    set("deadline", &mut draft.deadline, date(&job["validThrough"]));
}

/// Sites put raw line breaks inside strings, which JSON forbids; outside strings they are spaces anyway.
fn parse(block: &str) -> Option<Value> {
    let cleaned: String = block.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    serde_json::from_str(cleaned.trim()).ok()
}

/// The `JobPosting` in a block: the block itself, in a list, or in an `@graph`.
fn posting(data: &Value) -> Option<&Value> {
    match data {
        Value::Array(items) => items.iter().find_map(posting),
        Value::Object(map) => {
            let is_job = match &map.get("@type") {
                Some(Value::String(kind)) => kind == "JobPosting",
                Some(Value::Array(kinds)) => kinds.iter().any(|k| k == "JobPosting"),
                _ => false,
            };
            if is_job { Some(data) } else { map.get("@graph").and_then(posting) }
        }
        _ => None,
    }
}

/// The other way pages declare it: `itemprop` attributes on the page itself, read into the same
/// shape as the JSON form so one set of rules reads both.
fn microdata(html: &str) -> Option<Value> {
    if !html.contains("JobPosting") {
        return None;
    }
    let page = dom_query::Document::from(html);
    let job = page.select(r#"[itemscope][itemtype$="JobPosting"]"#);
    let node = job.nodes().first()?;
    Some(item(node))
}

/// One item and the properties under it, down to the next item inside.
fn item(node: &dom_query::NodeRef) -> Value {
    let mut map = serde_json::Map::new();
    let mut stack: Vec<dom_query::NodeRef> = node.element_children();
    stack.reverse();
    while let Some(child) = stack.pop() {
        let nested = child.has_attr("itemscope");
        if let Some(names) = child.attr("itemprop") {
            let value = if nested { item(&child) } else { Value::String(property(&child)) };
            for name in names.split_whitespace() {
                // The first one wins, as on the page from the top.
                map.entry(name.to_string()).or_insert_with(|| value.clone());
            }
        }
        if !nested {
            let mut children = child.element_children();
            children.reverse();
            stack.extend(children);
        }
    }
    Value::Object(map)
}

/// A property's value: from `content` or `datetime` when given, else the text.
fn property(node: &dom_query::NodeRef) -> String {
    node.attr("content").or_else(|| node.attr("datetime")).map(|v| v.to_string()).unwrap_or_else(|| node.text().to_string())
}

fn company(organization: &Value) -> Option<String> {
    match organization {
        Value::Object(_) => text(&organization["name"]),
        other => text(other),
    }
}

fn city(job: &Value) -> Option<String> {
    let places = match &job["jobLocation"] {
        Value::Array(places) => places.clone(),
        Value::Null => Vec::new(),
        place => vec![place.clone()],
    };
    // A job offered in several offices names each of them once, in the posting's order.
    let mut named: Vec<String> = Vec::new();
    for place in &places {
        let city = match &place["address"] {
            Value::Object(_) => text(&place["address"]["addressLocality"]),
            Value::String(_) => None,
            _ => text(&place["addressLocality"]),
        };
        if let Some(city) = city.filter(|city| !named.contains(city)) {
            named.push(city);
        }
    }
    let remote = text(&job["jobLocationType"]).is_some_and(|kind| kind.eq_ignore_ascii_case("TELECOMMUTE"));
    if named.is_empty() {
        return remote.then(|| "Remote".to_string());
    }
    Some(named.join(", "))
}

/// A yearly amount, or the lower end of a yearly range. Other periods would need guessing.
fn salary(base: &Value) -> (Option<String>, Option<String>) {
    let currency = text(&base["currency"]).map(|c| c.to_uppercase());
    let value = &base["value"];
    let (amount, unit) = match value {
        Value::Object(_) => (number(&value["value"]).or_else(|| number(&value["minValue"])), text(&value["unitText"])),
        other => (number(other), text(&base["unitText"])),
    };
    let yearly = unit.is_none_or(|unit| unit.eq_ignore_ascii_case("YEAR"));
    let amount = amount.filter(|a| *a > 0.0 && yearly).map(|a| a.to_string());
    (amount, currency)
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// The date as the posting writes it: the first ten characters, when they are a date.
fn date(value: &Value) -> Option<String> {
    let typed = text(value)?;
    let day = typed.get(..10)?;
    let parts: Vec<&str> = day.split('-').collect();
    let ok = parts.len() == 3
        && parts[0].len() == 4
        && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
        && (1..=12).contains(&parts[1].parse::<u32>().ok()?)
        && (1..=31).contains(&parts[2].parse::<u32>().ok()?);
    ok.then(|| day.to_string())
}

/// A short value as plain text: tags removed, entities decoded, spaces collapsed.
pub(crate) fn text(value: &Value) -> Option<String> {
    let raw = match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    let plain = decode(&TAG.replace_all(&decode(&raw), " "));
    let tidy = squash(&plain);
    (!tidy.is_empty()).then_some(tidy)
}

/// HTML entities: numbers, and the named ones postings use.
pub(crate) fn decode(raw: &str) -> String {
    static ENTITY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&(#[0-9]{1,7}|#[xX][0-9a-fA-F]{1,6}|[a-zA-Z]{2,8});").unwrap());
    ENTITY
        .replace_all(raw, |caps: &regex::Captures| {
            let name = &caps[1];
            let code = if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                u32::from_str_radix(hex, 16).ok()
            } else if let Some(dec) = name.strip_prefix('#') {
                dec.parse().ok()
            } else {
                named(name)
            };
            code.and_then(char::from_u32).map(String::from).unwrap_or_else(|| caps[0].to_string())
        })
        .into_owned()
}

fn named(name: &str) -> Option<u32> {
    Some(match name {
        "amp" => 38, "lt" => 60, "gt" => 62, "quot" => 34, "apos" => 39, "nbsp" => 160, "shy" => 173,
        "auml" => 228, "ouml" => 246, "uuml" => 252, "Auml" => 196, "Ouml" => 214, "Uuml" => 220, "szlig" => 223,
        "eacute" => 233, "egrave" => 232, "agrave" => 224, "ccedil" => 231, "euro" => 8364,
        "ndash" => 8211, "mdash" => 8212, "bull" => 8226, "hellip" => 8230, "middot" => 183,
        "lsquo" => 8216, "rsquo" => 8217, "ldquo" => 8220, "rdquo" => 8221, "bdquo" => 8222,
        _ => return None,
    })
}

/// Fewer words than this and the page is taken to need its scripts.
pub(crate) const FEW_WORDS: usize = 150;

/// How many words a reader would see on the page without its scripts.
pub(crate) fn words(html: &str) -> usize {
    static HIDDEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<(script|style|noscript|template|head)\b[^>]*>.*?</(script|style|noscript|template|head)>").unwrap());
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    TAG.replace_all(&HIDDEN.replace_all(html, " "), " ").split_whitespace().count()
}

/// The posting as lines a reader would see: the page's own `JobPosting` description when it
/// has one of at least five lines, otherwise the visible page.
pub(crate) fn lines(html: &str) -> Vec<String> {
    let description = BLOCK
        .captures_iter(html)
        .filter_map(|block| parse(&block[1]))
        .find_map(|data| posting(&data).and_then(|job| job["description"].as_str().map(String::from)));
    if let Some(description) = description {
        // Sites often escape the description twice.
        let mut markup = description.replace("\\n", "\n");
        loop {
            let decoded = decode(&markup);
            if decoded == markup {
                break;
            }
            markup = decoded;
        }
        let lines = visible_lines(&markup);
        if lines.len() >= 5 {
            return lines;
        }
    }
    visible_lines(html)
}

/// Pasted text as lines, cleaned the same way as a page's.
pub(crate) fn text_lines(text: &str) -> Vec<String> {
    text.lines().filter_map(tidy_line).collect()
}

fn visible_lines(markup: &str) -> Vec<String> {
    static HIDDEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?is)<(script|style|noscript|template|svg|head|nav|footer|header)\b[^>]*>.*?</(script|style|noscript|template|svg|head|nav|footer|header)>").unwrap()
    });
    static BREAK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<(br|/p|/li|/h\d|/div|/tr|li|p|h\d)\b[^>]*>").unwrap());
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    let shown = HIDDEN.replace_all(markup, " ");
    let broken = BREAK.replace_all(&shown, "\n");
    let plain = decode(&TAG.replace_all(&broken, " "));
    plain.split('\n').filter_map(tidy_line).collect()
}

fn tidy_line(line: &str) -> Option<String> {
    let tidy = squash(line);
    let tidy = tidy.trim_matches(|c: char| matches!(c, '•' | '·' | '-' | '*' | '–') || c.is_whitespace());
    (tidy.chars().count() > 1).then(|| tidy.to_string())
}

/// The page's main heading, or its title: where the posting starts on a long page.
pub(crate) fn heading(html: &str) -> Option<String> {
    static H1: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<h1\b[^>]*>(.*?)</h1>").unwrap());
    static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title\b[^>]*>(.*?)</title>").unwrap());
    H1.captures(html).or_else(|| TITLE.captures(html)).and_then(|found| text(&Value::String(found[1].to_string())))
}

/// Runs of spaces, tabs and line breaks become one space, with none at the ends. Soft hyphens
/// go, so titles and folder names come out clean.
fn squash(text: &str) -> String {
    text.replace('\u{ad}', "").split_whitespace().collect::<Vec<_>>().join(" ")
}
