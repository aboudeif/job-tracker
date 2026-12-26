use job_tracker_core::{export, import, HistoryEntry, Job, JobFilter, Store};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

struct AppState(Mutex<Store>);

fn err<T>(r: anyhow::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

#[tauri::command]
fn list_jobs(state: State<AppState>, filter: JobFilter) -> Result<Vec<Job>, String> {
    err(state.0.lock().unwrap().list(&filter))
}

#[tauri::command]
fn get_job(state: State<AppState>, id: i64) -> Result<Option<Job>, String> {
    err(state.0.lock().unwrap().get(id))
}

#[tauri::command]
fn save_job(state: State<AppState>, job: Job) -> Result<i64, String> {
    let store = state.0.lock().unwrap();
    match job.id {
        Some(id) => err(store.update(&job)).map(|_| id),
        None => err(store.insert(&job)),
    }
}

#[tauri::command]
fn delete_job(state: State<AppState>, id: i64) -> Result<(), String> {
    err(state.0.lock().unwrap().delete(id))
}

#[tauri::command]
fn job_history(state: State<AppState>, id: i64) -> Result<Vec<HistoryEntry>, String> {
    err(state.0.lock().unwrap().history(id))
}

#[tauri::command]
fn counts_by_status(state: State<AppState>) -> Result<Vec<(String, i64)>, String> {
    err(state.0.lock().unwrap().counts_by_status())
}

#[tauri::command]
fn import_preview(path: String, sheet: Option<String>) -> Result<import::ImportPreview, String> {
    err(import::preview(&PathBuf::from(path), sheet.as_deref()))
}

#[tauri::command]
fn import_commit(
    state: State<AppState>,
    path: String,
    sheet: Option<String>,
    mapping: Vec<String>,
) -> Result<import::ImportReport, String> {
    let (jobs, report) = err(import::import(&PathBuf::from(path), sheet.as_deref(), &mapping))?;
    let mut store = state.0.lock().unwrap();
    err(store.insert_many(&jobs))?;
    Ok(report)
}

#[tauri::command]
fn export_jobs(state: State<AppState>, path: String, format: String) -> Result<usize, String> {
    let jobs = err(state.0.lock().unwrap().list(&JobFilter::default()))?;
    let p = PathBuf::from(path);
    match format.as_str() {
        "csv" => err(export::export_csv(&jobs, &p))?,
        _ => err(export::export_xlsx(&jobs, &p))?,
    }
    Ok(jobs.len())
}

#[tauri::command]
fn export_template(path: String) -> Result<(), String> {
    err(export::write_template(&PathBuf::from(path)))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let store = Store::open(&dir.join("jobs.db"))?;
            app.manage(AppState(Mutex::new(store)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_jobs, get_job, save_job, delete_job, job_history,
            counts_by_status, import_preview, import_commit,
            export_jobs, export_template
        ])
        .run(tauri::generate_context!())
        .expect("error while running Job Tracker");
}
