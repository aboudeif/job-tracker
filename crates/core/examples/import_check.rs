//! Usage: cargo run --example import_check -- <sheet.xlsx> [out.xlsx]
use job_tracker_core::{export, import, Store, JobFilter};
use std::path::Path;
fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let path = Path::new(&args[1]);
    let preview = import::preview(path, None)?;
    println!("sheets={:?} chosen={} headers={} data_rows={}",
        preview.sheet_names, preview.sheet, preview.headers.len(), preview.total_rows);
    println!("mapping={:?}", preview.suggested_mapping);
    let (jobs, report) = import::import(path, None, &preview.suggested_mapping)?;
    println!("imported={} skipped_empty={} by_status={:?}",
        report.imported, report.skipped_empty, report.by_status);
    let mut store = Store::open_in_memory()?;
    store.insert_many(&jobs)?;
    println!("db_counts={:?}", store.counts_by_status()?);
    let all = store.list(&JobFilter::default())?;
    println!("db_rows={}", all.len());
    if let Some(out) = args.get(2) {
        export::export_xlsx(&all, Path::new(out))?;
        // round-trip
        let p2 = import::preview(Path::new(out), None)?;
        let (jobs2, report2) = import::import(Path::new(out), None, &p2.suggested_mapping)?;
        println!("roundtrip_imported={} by_status={:?}", report2.imported, report2.by_status);
        assert_eq!(jobs2.len(), jobs.len());
    }
    Ok(())
}
