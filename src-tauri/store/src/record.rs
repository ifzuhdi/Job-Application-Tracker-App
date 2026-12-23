use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Application {
    pub id: String,
    pub job_title: String,
    pub company: String,
    pub city: String,
    pub link: String,
    pub status: String,
    pub salary: Option<f64>,
    pub currency: String,
    /// `YYYY-MM-DD`
    pub applied_date: Option<String>,
    /// `YYYY-MM-DD`
    pub offer_date: Option<String>,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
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
    pub notes: String,
}
