use job_tracker_core::{export, import, Job, JobFilter, Status, Store};

#[test]
fn crud_status_history_and_filter() {
    let store = Store::open_in_memory().unwrap();
    let mut j = Job { title: "Backend Dev".into(), company: "Acme".into(),
        score: Some(90.0), ..Default::default() };
    let id = store.insert(&j).unwrap();
    j.id = Some(id);
    j.status = Status::Applied;
    store.update(&j).unwrap();
    let hist = store.history(id).unwrap();
    assert!(hist.iter().any(|h| h.event == "status_changed"));
    let f = JobFilter { status: Some(Status::Applied), min_score: Some(80.0), ..Default::default() };
    assert_eq!(store.list(&f).unwrap().len(), 1);
}

#[test]
fn xlsx_roundtrip_preserves_status_colours() {
    let dir = std::env::temp_dir().join("job-tracker-test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("roundtrip.xlsx");
    let jobs = vec![
        Job { title: "A".into(), company: "X".into(), status: Status::Applied, score: Some(88.0), ..Default::default() },
        Job { title: "B".into(), company: "Y".into(), status: Status::Closed, ..Default::default() },
        Job { title: "C".into(), company: "Z".into(), status: Status::InProcess, ..Default::default() },
        Job { title: "D".into(), company: "W".into(), status: Status::Open, ..Default::default() },
    ];
    export::export_xlsx(&jobs, &path).unwrap();
    let preview = import::preview(&path, None).unwrap();
    assert_eq!(preview.sheet, "Applications");
    // drop the explicit Status column from mapping to prove colours alone work
    let mapping: Vec<String> = preview.suggested_mapping.iter()
        .map(|m| if m == "status" { String::new() } else { m.clone() }).collect();
    let (back, report) = import::import(&path, None, &mapping).unwrap();
    assert_eq!(back.len(), 4);
    assert_eq!(report.by_status.get("applied"), Some(&1));
    assert_eq!(report.by_status.get("closed"), Some(&1));
    assert_eq!(report.by_status.get("in_process"), Some(&1));
    assert_eq!(report.by_status.get("open"), Some(&1));
    assert_eq!(back[0].score, Some(88.0));
}

#[test]
fn csv_roundtrip_and_header_detection() {
    let dir = std::env::temp_dir().join("job-tracker-test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("jobs.csv");
    std::fs::write(&path, "Position,Employer,Score,Status\nDev,Acme,77,applied\nQA,Beta,50,open\n").unwrap();
    let preview = import::preview(&path, None).unwrap();
    assert_eq!(preview.suggested_mapping, vec!["title", "company", "score", "status"]);
    let (jobs, _) = import::import(&path, None, &preview.suggested_mapping).unwrap();
    assert_eq!(jobs.len(), 2);
    assert_eq!(jobs[0].status, Status::Applied);
    let out = dir.join("out.csv");
    export::export_csv(&jobs, &out).unwrap();
    assert!(std::fs::read_to_string(out).unwrap().contains("Acme"));
}
