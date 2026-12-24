//! Narrowing and ordering the list, as the old app did.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::{Application, Result, Store};

/// The sort orders and their names, in the order they are offered. The first is the default.
pub const SORTS: [(&str, &str); 7] = [
    ("applied_desc", "Newest applied"),
    ("applied_asc", "Oldest applied"),
    ("updated_desc", "Recently updated"),
    ("company_asc", "Company A–Z"),
    ("job_asc", "Title A–Z"),
    ("status_asc", "Status progress"),
    ("salary_desc", "Salary"),
];

/// Statuses from least to furthest along.
const PROGRESS: [&str; 6] = ["rejected", "no_answer", "interview_1", "interview_2", "interview_3", "accepted"];

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Query {
    pub search: String,
    /// Empty for all, a status key, or `interviews` for any interview.
    pub status: String,
    pub sort: String,
}

/// How many applications there are of each sort, whatever is being shown.
#[derive(Debug, Default, Serialize)]
pub struct Counts {
    pub total: usize,
    pub waiting: usize,
    pub interviews: usize,
    pub accepted: usize,
    pub rejected: usize,
}

#[derive(Debug, Serialize)]
pub struct Found {
    /// The applications to show, in order.
    pub ids: Vec<String>,
    pub counts: Counts,
}

impl Store {
    pub fn find(&self, query: &Query) -> Result<Found> {
        let mut apps = self.list()?;
        let counts = counts(&apps);
        let search = query.search.trim().to_lowercase();
        apps.retain(|app| {
            let wanted = match query.status.as_str() {
                "" => true,
                "interviews" => app.status.starts_with("interview_"),
                status => app.status == status,
            };
            wanted
                && [&app.job_title, &app.company, &app.city, &app.notes]
                    .iter()
                    .any(|text| text.to_lowercase().contains(&search))
        });
        apps.sort_by(|a, b| compare(&query.sort, a, b));
        Ok(Found { ids: apps.into_iter().map(|app| app.id).collect(), counts })
    }
}

/// How many applications there are with each status.
pub(crate) fn counts(apps: &[Application]) -> Counts {
    let mut counts = Counts { total: apps.len(), ..Default::default() };
    for app in apps {
        match app.status.as_str() {
            "no_answer" => counts.waiting += 1,
            "accepted" => counts.accepted += 1,
            "rejected" => counts.rejected += 1,
            status if status.starts_with("interview_") => counts.interviews += 1,
            _ => {}
        }
    }
    counts
}

fn compare(sort: &str, a: &Application, b: &Application) -> Ordering {
    let company = || alphabetical(&a.company).cmp(&alphabetical(&b.company));
    let title = || alphabetical(&a.job_title).cmp(&alphabetical(&b.job_title));
    // An application without a date counts as the oldest.
    let newer = || b.applied_date.cmp(&a.applied_date);
    let progress = |app: &Application| PROGRESS.iter().position(|status| *status == app.status);
    match sort {
        "applied_asc" => newer().reverse().then_with(company),
        "updated_desc" => b.updated_at.cmp(&a.updated_at),
        "company_asc" => company().then_with(title),
        "job_asc" => title(),
        "status_asc" => progress(b).cmp(&progress(a)).then_with(newer),
        "salary_desc" => b.salary.unwrap_or(-1.0).total_cmp(&a.salary.unwrap_or(-1.0)),
        _ => newer().then_with(company),
    }
}

/// Text as it sorts in a German list: capitals, umlauts and accents do not matter.
fn alphabetical(text: &str) -> String {
    text.to_lowercase()
        .replace('ß', "ss")
        .chars()
        .map(|letter| match letter {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'è' | 'é' | 'ê' | 'ë' | 'ę' | 'ě' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ł' => 'l',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'ř' => 'r',
            'ś' | 'š' => 's',
            'ù' | 'ú' | 'û' | 'ü' | 'ů' => 'u',
            'ý' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            other => other,
        })
        .collect()
}
