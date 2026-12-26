//! Job Tracker core: SQLite storage plus Excel/CSV import & export.
//! No GUI dependencies, so it builds and tests anywhere.

pub mod db;
pub mod export;
pub mod import;
pub mod model;
pub mod xlsx;

pub use db::Store;
pub use model::{HistoryEntry, Job, JobFilter, Status};
