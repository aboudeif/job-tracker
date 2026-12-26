use crate::model::{Job, Status, FIELDS};
use crate::xlsx;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreview {
    pub sheet_names: Vec<String>,
    pub sheet: String,
    pub headers: Vec<String>,
    /// header index -> field name ("" = ignore column)
    pub suggested_mapping: Vec<String>,
    pub sample_rows: Vec<Vec<String>>,
    pub total_rows: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImportReport {
    pub imported: usize,
    pub skipped_empty: usize,
    pub by_status: HashMap<String, usize>,
}

fn normalize(s: &str) -> String {
    s.to_ascii_lowercase().chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Guess which field a spreadsheet header corresponds to.
pub fn detect_field(header: &str) -> Option<&'static str> {
    let h = normalize(header);
    if h.is_empty() { return None; }
    // exact label match first
    for (field, label) in FIELDS {
        if normalize(label) == h || *field == h.replace(' ', "_") {
            return Some(field);
        }
    }
    let aliases: &[(&str, &[&str])] = &[
        ("title", &["job title", "title", "position", "role", "job"]),
        ("company", &["company", "employer", "organisation", "organization"]),
        ("location", &["location", "city", "country"]),
        ("work_arrangement", &["work arrangement", "arrangement", "remote", "work type", "onsite remote"]),
        ("employment_type", &["employment type", "contract type", "job type"]),
        ("required_experience", &["required experience", "experience", "years", "seniority"]),
        ("salary", &["salary", "compensation", "pay"]),
        ("tech_stack", &["technology stack", "tech stack", "stack", "technologies", "skills"]),
        ("score", &["suitability score", "score", "match", "rating"]),
        ("why_matches", &["why it matches", "why matches", "match reason"]),
        ("missing_requirements", &["missing requirements", "what to study", "gaps", "missing"]),
        ("description", &["job description", "description", "details"]),
        ("date_found", &["date found", "found", "added"]),
        ("publication_date", &["publication date", "published", "posted"]),
        ("deadline", &["application deadline", "deadline", "closing date"]),
        ("application_date", &["application date", "applied on", "date applied", "applied"]),
        ("process_status", &["process status", "process", "stage", "progress"]),
        ("application_link", &["application link", "link", "url", "apply link", "job link"]),
        ("verification_status", &["verification status", "verification", "verified"]),
        ("status", &["status", "state"]),
        ("notes", &["notes", "note", "comments"]),
    ];
    for (field, names) in aliases {
        if names.contains(&h.as_str()) { return Some(field); }
    }
    // substring fallback, longest alias wins
    let mut best: Option<(&str, usize)> = None;
    for (field, names) in aliases {
        for n in *names {
            if h.contains(n) && best.map(|(_, l)| n.len() > l).unwrap_or(true) {
                best = Some((field, n.len()));
            }
        }
    }
    best.map(|(f, _)| f)
}

struct Table {
    sheet_names: Vec<String>,
    sheet: String,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    row_fills: Vec<Option<String>>,
}

fn read_table(path: &Path, sheet: Option<&str>) -> Result<Table> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "csv" || ext == "tsv" {
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(if ext == "tsv" { b'\t' } else { b',' })
            .flexible(true).from_path(path)?;
        let headers: Vec<String> = rdr.headers()?.iter().map(|s| s.to_string()).collect();
        let mut rows = Vec::new();
        for rec in rdr.records() {
            rows.push(rec?.iter().map(|s| s.to_string()).collect());
        }
        let n = rows.len();
        Ok(Table {
            sheet_names: vec!["CSV".into()], sheet: "CSV".into(),
            headers, rows, row_fills: vec![None; n],
        })
    } else {
        let sheets = xlsx::read_xlsx(path)?;
        let names: Vec<String> = sheets.iter().map(|s| s.name.clone()).collect();
        // default: first sheet that is not a legend/notes sheet
        let chosen = sheet
            .and_then(|want| sheets.iter().find(|s| s.name == want))
            .or_else(|| sheets.iter().find(|s| {
                let n = s.name.to_ascii_lowercase();
                n != "legend" && n != "readme" && n != "notes"
            }))
            .unwrap_or(&sheets[0]);
        let mut rows = chosen.rows.clone();
        let mut fills = chosen.row_fills.clone();
        let headers = if rows.is_empty() { Vec::new() } else { rows.remove(0) };
        if !fills.is_empty() { fills.remove(0); }
        Ok(Table {
            sheet_names: names, sheet: chosen.name.clone(),
            headers, rows, row_fills: fills,
        })
    }
}

pub fn preview(path: &Path, sheet: Option<&str>) -> Result<ImportPreview> {
    let t = read_table(path, sheet)?;
    let suggested_mapping = t.headers.iter()
        .map(|h| detect_field(h).unwrap_or("").to_string()).collect();
    Ok(ImportPreview {
        sheet_names: t.sheet_names,
        sheet: t.sheet,
        headers: t.headers,
        suggested_mapping,
        sample_rows: t.rows.iter().take(5).cloned().collect(),
        total_rows: t.rows.len(),
    })
}

/// Import with an explicit column mapping (header index -> field, "" = ignore).
/// Row fill colours set the status unless a status column is mapped.
pub fn import(path: &Path, sheet: Option<&str>, mapping: &[String]) -> Result<(Vec<Job>, ImportReport)> {
    let t = read_table(path, sheet)?;
    let has_status_col = mapping.iter().any(|m| m == "status");
    let mut jobs = Vec::new();
    let mut report = ImportReport::default();
    for (i, row) in t.rows.iter().enumerate() {
        if row.iter().all(|c| c.trim().is_empty()) {
            report.skipped_empty += 1;
            continue;
        }
        let mut job = Job::default();
        for (col, field) in mapping.iter().enumerate() {
            if field.is_empty() { continue; }
            if let Some(v) = row.get(col) {
                job.set_field(field, v);
            }
        }
        if !has_status_col {
            if let Some(Some(rgb)) = t.row_fills.get(i) {
                if let Some(s) = Status::from_fill_rgb(rgb) {
                    job.status = s;
                }
            }
        }
        *report.by_status.entry(job.status.as_str().to_string()).or_insert(0) += 1;
        jobs.push(job);
    }
    report.imported = jobs.len();
    Ok((jobs, report))
}
