use crate::model::{Job, FIELDS};
use anyhow::Result;
use rust_xlsxwriter::{Format, Workbook};
use std::path::Path;

pub fn export_csv(jobs: &[Job], path: &Path) -> Result<()> {
    let mut wtr = csv::Writer::from_path(path)?;
    wtr.write_record(FIELDS.iter().map(|(_, label)| *label))?;
    for job in jobs {
        wtr.write_record(FIELDS.iter().map(|(field, _)| job.get_field(field)))?;
    }
    wtr.flush()?;
    Ok(())
}

/// Export .xlsx with a Legend sheet and status row colours
/// (green=applied, red=closed, light blue=in process, none=open).
pub fn export_xlsx(jobs: &[Job], path: &Path) -> Result<()> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet().set_name("Applications")?;
    let header_fmt = Format::new().set_bold();
    for (col, (_, label)) in FIELDS.iter().enumerate() {
        ws.write_with_format(0, col as u16, *label, &header_fmt)?;
    }
    ws.set_freeze_panes(1, 0)?;
    for (i, job) in jobs.iter().enumerate() {
        let row = (i + 1) as u32;
        let fmt = job.status.fill_rgb()
            .map(|rgb| Format::new().set_background_color(rgb));
        for (col, (field, _)) in FIELDS.iter().enumerate() {
            let v = job.get_field(field);
            match &fmt {
                Some(f) => { ws.write_with_format(row, col as u16, v.as_str(), f)?; }
                None => { ws.write(row, col as u16, v.as_str())?; }
            }
        }
    }
    let legend = wb.add_worksheet().set_name("Legend")?;
    legend.write(0, 0, "Row colour")?;
    legend.write(0, 1, "Meaning")?;
    let entries = [
        ("C6EFCE", "Applied"),
        ("FFC7CE", "Closed / not suitable / do not apply"),
        ("DDEBF7", "In process (preparation through interview)"),
    ];
    for (i, (rgb, meaning)) in entries.iter().enumerate() {
        let f = Format::new().set_background_color(*rgb);
        legend.write_with_format((i + 1) as u32, 0, *rgb, &f)?;
        legend.write((i + 1) as u32, 1, *meaning)?;
    }
    legend.write(4, 0, "None")?;
    legend.write(4, 1, "Open / undecided")?;
    wb.save(path)?;
    Ok(())
}

/// Blank template: headers + Legend + one example row.
pub fn write_template(path: &Path) -> Result<()> {
    let example = Job {
        title: "Backend Developer".into(),
        company: "Example Co".into(),
        location: "Remote".into(),
        work_arrangement: "Fully remote".into(),
        score: Some(85.0),
        status: crate::model::Status::Open,
        ..Default::default()
    };
    export_xlsx(&[example], path)
}
