use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Open,
    Applied,
    InProcess,
    Closed,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Applied => "applied",
            Status::InProcess => "in_process",
            Status::Closed => "closed",
        }
    }
    pub fn from_str(s: &str) -> Status {
        match s.trim().to_ascii_lowercase().replace([' ', '-'], "_").as_str() {
            "applied" => Status::Applied,
            "in_process" | "in_progress" | "interview" | "interviewing" => Status::InProcess,
            "closed" | "rejected" | "not_suitable" | "do_not_apply" => Status::Closed,
            _ => Status::Open,
        }
    }
    /// Excel row fill colour (ARGB suffix) used for this status on export,
    /// and recognised on import.
    pub fn fill_rgb(&self) -> Option<&'static str> {
        match self {
            Status::Applied => Some("C6EFCE"),
            Status::Closed => Some("FFC7CE"),
            Status::InProcess => Some("DDEBF7"),
            Status::Open => None,
        }
    }
    pub fn from_fill_rgb(rgb: &str) -> Option<Status> {
        let rgb = rgb.trim().to_ascii_uppercase();
        let tail = if rgb.len() > 6 { &rgb[rgb.len() - 6..] } else { &rgb };
        match tail {
            "C6EFCE" => Some(Status::Applied),
            "FFC7CE" => Some(Status::Closed),
            "DDEBF7" => Some(Status::InProcess),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Job {
    pub id: Option<i64>,
    pub title: String,
    pub company: String,
    pub location: String,
    pub work_arrangement: String,
    pub employment_type: String,
    pub required_experience: String,
    pub salary: String,
    pub tech_stack: String,
    pub score: Option<f64>,
    pub why_matches: String,
    pub missing_requirements: String,
    pub description: String,
    pub date_found: String,
    pub publication_date: String,
    pub deadline: String,
    pub application_date: String,
    pub process_status: String,
    pub application_link: String,
    pub verification_status: String,
    pub status: Status,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Canonical fields, in tracker-column order. Used for import mapping,
/// export headers and the blank template.
pub const FIELDS: &[(&str, &str)] = &[
    ("title", "Job title"),
    ("company", "Company"),
    ("location", "Location"),
    ("work_arrangement", "Work arrangement"),
    ("employment_type", "Employment type"),
    ("required_experience", "Required experience"),
    ("salary", "Salary (if disclosed)"),
    ("tech_stack", "Technology stack"),
    ("score", "Suitability score (0-100)"),
    ("why_matches", "Why it matches"),
    ("missing_requirements", "What to study / Missing requirements"),
    ("description", "Job description"),
    ("date_found", "Date found"),
    ("publication_date", "Publication date"),
    ("deadline", "Application deadline"),
    ("application_date", "Application date"),
    ("process_status", "Process status"),
    ("application_link", "Application link"),
    ("verification_status", "Verification status"),
    ("status", "Status"),
    ("notes", "Notes"),
];

impl Job {
    pub fn get_field(&self, field: &str) -> String {
        match field {
            "title" => self.title.clone(),
            "company" => self.company.clone(),
            "location" => self.location.clone(),
            "work_arrangement" => self.work_arrangement.clone(),
            "employment_type" => self.employment_type.clone(),
            "required_experience" => self.required_experience.clone(),
            "salary" => self.salary.clone(),
            "tech_stack" => self.tech_stack.clone(),
            "score" => self.score.map(|s| {
                if s.fract() == 0.0 { format!("{}", s as i64) } else { format!("{s}") }
            }).unwrap_or_default(),
            "why_matches" => self.why_matches.clone(),
            "missing_requirements" => self.missing_requirements.clone(),
            "description" => self.description.clone(),
            "date_found" => self.date_found.clone(),
            "publication_date" => self.publication_date.clone(),
            "deadline" => self.deadline.clone(),
            "application_date" => self.application_date.clone(),
            "process_status" => self.process_status.clone(),
            "application_link" => self.application_link.clone(),
            "verification_status" => self.verification_status.clone(),
            "status" => self.status.as_str().to_string(),
            "notes" => self.notes.clone(),
            _ => String::new(),
        }
    }
    pub fn set_field(&mut self, field: &str, value: &str) {
        let v = value.trim().to_string();
        match field {
            "title" => self.title = v,
            "company" => self.company = v,
            "location" => self.location = v,
            "work_arrangement" => self.work_arrangement = v,
            "employment_type" => self.employment_type = v,
            "required_experience" => self.required_experience = v,
            "salary" => self.salary = v,
            "tech_stack" => self.tech_stack = v,
            "score" => self.score = v.parse::<f64>().ok(),
            "why_matches" => self.why_matches = v,
            "missing_requirements" => self.missing_requirements = v,
            "description" => self.description = v,
            "date_found" => self.date_found = v,
            "publication_date" => self.publication_date = v,
            "deadline" => self.deadline = v,
            "application_date" => self.application_date = v,
            "process_status" => self.process_status = v,
            "application_link" => self.application_link = v,
            "verification_status" => self.verification_status = v,
            "status" => self.status = Status::from_str(&v),
            "notes" => self.notes = v,
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JobFilter {
    pub query: Option<String>,
    pub status: Option<Status>,
    pub min_score: Option<f64>,
    /// "score" | "date_found" | "deadline" | "company" | "updated_at"
    pub sort_by: Option<String>,
    pub descending: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub job_id: i64,
    pub event: String,
    pub detail: String,
    pub created_at: String,
}
