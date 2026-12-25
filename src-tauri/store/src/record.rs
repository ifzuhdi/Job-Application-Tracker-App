use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Application {
    pub id: String,
    pub job_title: String,
    pub company: String,
    pub city: String,
    pub link: String,
    /// A key of [`STATUSES`].
    pub status: String,
    /// `YYYY-MM-DD`, empty while there is no answer.
    pub status_date: Option<String>,
    /// The timeline entry that dates the status, worked out on reading.
    pub status_event: Option<String>,
    /// Days since applying, while there is no answer.
    pub waiting_days: Option<i64>,
    /// Oldest first by their date.
    pub events: Vec<Event>,
    /// Whether files attached before job folders are still kept for it.
    pub attached: bool,
    /// The job's folder relative to the working folder, with "/" between parts.
    pub folder: Option<String>,
    pub salary: Option<f64>,
    pub currency: String,
    /// `YYYY-MM-DD`
    pub applied_date: Option<String>,
    /// `YYYY-MM-DD`
    pub offer_date: Option<String>,
    /// When the posting went up, `YYYY-MM-DD`.
    pub posted_date: Option<String>,
    /// The posting's apply-by date, `YYYY-MM-DD`.
    pub deadline: Option<String>,
    pub notes: String,
    /// Company profile, in paragraphs.
    pub profile: String,
    /// Tasks, one per line.
    pub tasks: String,
    /// Qualifications, one per line.
    pub quals: String,
    pub created_at: String,
    pub updated_at: String,
}

/// The statuses and what they are called, in one place.
pub const STATUSES: [(&str, &str); 6] = [
    ("no_answer", "No answer"),
    ("rejected", "Rejected"),
    ("interview_1", "Interview 1"),
    ("interview_2", "Interview 2"),
    ("interview_3", "Interview 3"),
    ("accepted", "Accepted"),
];

/// One timeline entry.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Event {
    pub id: String,
    pub status: String,
    /// `YYYY-MM-DD`
    pub date: String,
    pub note: String,
}

/// What the form sends, as typed. The store reads and checks it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Fields {
    pub job_title: String,
    pub company: String,
    pub city: String,
    pub link: String,
    pub salary: String,
    pub currency: String,
    /// `DD.MM.YYYY` or `YYYY-MM-DD`
    pub applied_date: String,
    pub offer_date: String,
    pub posted_date: String,
    pub deadline: String,
    pub notes: String,
    /// Empty keeps the status as it is.
    pub status: String,
    pub status_date: String,
    pub profile: String,
    pub tasks: String,
    pub quals: String,
    /// When a folder with the job's name is there and belongs to no job: "use" it, or make a
    /// "dated" one beside it. Empty asks first.
    pub same_named: String,
}
