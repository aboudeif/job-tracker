use crate::model::{HistoryEntry, Job, JobFilter, Status};
use anyhow::Result;
use rusqlite::{params, Connection, Row};
use std::path::Path;

pub struct Store {
    conn: Connection,
}

const COLS: &str = "id,title,company,location,work_arrangement,employment_type,\
required_experience,salary,tech_stack,score,why_matches,missing_requirements,\
description,date_found,publication_date,deadline,application_date,process_status,\
application_link,verification_status,status,notes,created_at,updated_at";

fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn row_to_job(r: &Row) -> rusqlite::Result<Job> {
    Ok(Job {
        id: Some(r.get(0)?),
        title: r.get(1)?,
        company: r.get(2)?,
        location: r.get(3)?,
        work_arrangement: r.get(4)?,
        employment_type: r.get(5)?,
        required_experience: r.get(6)?,
        salary: r.get(7)?,
        tech_stack: r.get(8)?,
        score: r.get(9)?,
        why_matches: r.get(10)?,
        missing_requirements: r.get(11)?,
        description: r.get(12)?,
        date_found: r.get(13)?,
        publication_date: r.get(14)?,
        deadline: r.get(15)?,
        application_date: r.get(16)?,
        process_status: r.get(17)?,
        application_link: r.get(18)?,
        verification_status: r.get(19)?,
        status: Status::from_str(&r.get::<_, String>(20)?),
        notes: r.get(21)?,
        created_at: r.get(22)?,
        updated_at: r.get(23)?,
    })
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }
    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }
    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;
             CREATE TABLE IF NOT EXISTS jobs (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               title TEXT NOT NULL DEFAULT '', company TEXT NOT NULL DEFAULT '',
               location TEXT NOT NULL DEFAULT '', work_arrangement TEXT NOT NULL DEFAULT '',
               employment_type TEXT NOT NULL DEFAULT '', required_experience TEXT NOT NULL DEFAULT '',
               salary TEXT NOT NULL DEFAULT '', tech_stack TEXT NOT NULL DEFAULT '',
               score REAL, why_matches TEXT NOT NULL DEFAULT '',
               missing_requirements TEXT NOT NULL DEFAULT '', description TEXT NOT NULL DEFAULT '',
               date_found TEXT NOT NULL DEFAULT '', publication_date TEXT NOT NULL DEFAULT '',
               deadline TEXT NOT NULL DEFAULT '', application_date TEXT NOT NULL DEFAULT '',
               process_status TEXT NOT NULL DEFAULT '', application_link TEXT NOT NULL DEFAULT '',
               verification_status TEXT NOT NULL DEFAULT '',
               status TEXT NOT NULL DEFAULT 'open', notes TEXT NOT NULL DEFAULT '',
               created_at TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL DEFAULT '');
             CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs(status);
             CREATE INDEX IF NOT EXISTS idx_jobs_company ON jobs(company);
             CREATE TABLE IF NOT EXISTS job_history (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               job_id INTEGER NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
               event TEXT NOT NULL, detail TEXT NOT NULL DEFAULT '',
               created_at TEXT NOT NULL DEFAULT '');",
        )?;
        Ok(Store { conn })
    }

    fn log(&self, job_id: i64, event: &str, detail: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO job_history(job_id,event,detail,created_at) VALUES(?1,?2,?3,?4)",
            params![job_id, event, detail, now()],
        )?;
        Ok(())
    }

    pub fn insert(&self, job: &Job) -> Result<i64> {
        let ts = now();
        self.conn.execute(
            "INSERT INTO jobs(title,company,location,work_arrangement,employment_type,\
             required_experience,salary,tech_stack,score,why_matches,missing_requirements,\
             description,date_found,publication_date,deadline,application_date,process_status,\
             application_link,verification_status,status,notes,created_at,updated_at) \
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",
            params![job.title, job.company, job.location, job.work_arrangement,
                job.employment_type, job.required_experience, job.salary, job.tech_stack,
                job.score, job.why_matches, job.missing_requirements, job.description,
                job.date_found, job.publication_date, job.deadline, job.application_date,
                job.process_status, job.application_link, job.verification_status,
                job.status.as_str(), job.notes, ts, ts],
        )?;
        let id = self.conn.last_insert_rowid();
        self.log(id, "created", &format!("status={}", job.status.as_str()))?;
        Ok(id)
    }

    pub fn insert_many(&mut self, jobs: &[Job]) -> Result<usize> {
        let tx = self.conn.transaction()?;
        let ts = now();
        {
            let mut stmt = tx.prepare(
                "INSERT INTO jobs(title,company,location,work_arrangement,employment_type,\
                 required_experience,salary,tech_stack,score,why_matches,missing_requirements,\
                 description,date_found,publication_date,deadline,application_date,process_status,\
                 application_link,verification_status,status,notes,created_at,updated_at) \
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)")?;
            for job in jobs {
                stmt.execute(params![job.title, job.company, job.location, job.work_arrangement,
                    job.employment_type, job.required_experience, job.salary, job.tech_stack,
                    job.score, job.why_matches, job.missing_requirements, job.description,
                    job.date_found, job.publication_date, job.deadline, job.application_date,
                    job.process_status, job.application_link, job.verification_status,
                    job.status.as_str(), job.notes, ts, ts])?;
            }
        }
        tx.commit()?;
        Ok(jobs.len())
    }

    pub fn update(&self, job: &Job) -> Result<()> {
        let id = job.id.ok_or_else(|| anyhow::anyhow!("job has no id"))?;
        let old = self.get(id)?;
        self.conn.execute(
            "UPDATE jobs SET title=?1,company=?2,location=?3,work_arrangement=?4,\
             employment_type=?5,required_experience=?6,salary=?7,tech_stack=?8,score=?9,\
             why_matches=?10,missing_requirements=?11,description=?12,date_found=?13,\
             publication_date=?14,deadline=?15,application_date=?16,process_status=?17,\
             application_link=?18,verification_status=?19,status=?20,notes=?21,updated_at=?22 \
             WHERE id=?23",
            params![job.title, job.company, job.location, job.work_arrangement,
                job.employment_type, job.required_experience, job.salary, job.tech_stack,
                job.score, job.why_matches, job.missing_requirements, job.description,
                job.date_found, job.publication_date, job.deadline, job.application_date,
                job.process_status, job.application_link, job.verification_status,
                job.status.as_str(), job.notes, now(), id],
        )?;
        if let Some(old) = old {
            if old.status != job.status {
                self.log(id, "status_changed",
                    &format!("{} -> {}", old.status.as_str(), job.status.as_str()))?;
            } else {
                self.log(id, "updated", "")?;
            }
        }
        Ok(())
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM jobs WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn get(&self, id: i64) -> Result<Option<Job>> {
        let mut stmt = self.conn.prepare(&format!("SELECT {COLS} FROM jobs WHERE id=?1"))?;
        let mut rows = stmt.query_map(params![id], row_to_job)?;
        Ok(rows.next().transpose()?)
    }

    pub fn list(&self, f: &JobFilter) -> Result<Vec<Job>> {
        let mut sql = format!("SELECT {COLS} FROM jobs WHERE 1=1");
        let mut args: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        if let Some(q) = &f.query {
            if !q.trim().is_empty() {
                sql += " AND (title LIKE ? OR company LIKE ? OR tech_stack LIKE ? OR location LIKE ?)";
                let pat = format!("%{}%", q.trim());
                for _ in 0..4 { args.push(Box::new(pat.clone())); }
            }
        }
        if let Some(s) = &f.status {
            sql += " AND status=?";
            args.push(Box::new(s.as_str().to_string()));
        }
        if let Some(ms) = f.min_score {
            sql += " AND score>=?";
            args.push(Box::new(ms));
        }
        let sort = match f.sort_by.as_deref() {
            Some("score") => "score",
            Some("date_found") => "date_found",
            Some("deadline") => "deadline",
            Some("company") => "company",
            _ => "updated_at",
        };
        let dir = if f.descending.unwrap_or(true) { "DESC" } else { "ASC" };
        sql += &format!(" ORDER BY {sort} {dir}, id DESC");
        let mut stmt = self.conn.prepare(&sql)?;
        let params: Vec<&dyn rusqlite::ToSql> = args.iter().map(|b| b.as_ref()).collect();
        let rows = stmt.query_map(params.as_slice(), row_to_job)?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn history(&self, job_id: i64) -> Result<Vec<HistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,job_id,event,detail,created_at FROM job_history \
             WHERE job_id=?1 ORDER BY id DESC")?;
        let rows = stmt.query_map(params![job_id], |r| Ok(HistoryEntry {
            id: r.get(0)?, job_id: r.get(1)?, event: r.get(2)?,
            detail: r.get(3)?, created_at: r.get(4)?,
        }))?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn counts_by_status(&self) -> Result<Vec<(String, i64)>> {
        let mut stmt = self.conn.prepare(
            "SELECT status, COUNT(*) FROM jobs GROUP BY status ORDER BY status")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }
}
