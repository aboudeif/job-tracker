export type Status = "open" | "applied" | "in_process" | "closed";

export interface Job {
  id: number | null;
  title: string; company: string; location: string; work_arrangement: string;
  employment_type: string; required_experience: string; salary: string;
  tech_stack: string; score: number | null; why_matches: string;
  missing_requirements: string; description: string; date_found: string;
  publication_date: string; deadline: string; application_date: string;
  process_status: string; application_link: string; verification_status: string;
  status: Status; notes: string; created_at: string; updated_at: string;
}

export const emptyJob = (): Job => ({
  id: null, title: "", company: "", location: "", work_arrangement: "",
  employment_type: "", required_experience: "", salary: "", tech_stack: "",
  score: null, why_matches: "", missing_requirements: "", description: "",
  date_found: "", publication_date: "", deadline: "", application_date: "",
  process_status: "", application_link: "", verification_status: "",
  status: "open", notes: "", created_at: "", updated_at: "",
});

export const FIELDS: [keyof Job, string][] = [
  ["title", "Job title"], ["company", "Company"], ["location", "Location"],
  ["work_arrangement", "Work arrangement"], ["employment_type", "Employment type"],
  ["required_experience", "Required experience"], ["salary", "Salary (if disclosed)"],
  ["tech_stack", "Technology stack"], ["score", "Suitability score (0-100)"],
  ["why_matches", "Why it matches"],
  ["missing_requirements", "What to study / Missing requirements"],
  ["description", "Job description"], ["date_found", "Date found"],
  ["publication_date", "Publication date"], ["deadline", "Application deadline"],
  ["application_date", "Application date"], ["process_status", "Process status"],
  ["application_link", "Application link"], ["verification_status", "Verification status"],
  ["status", "Status"], ["notes", "Notes"],
];

export const STATUS_LABEL: Record<Status, string> = {
  open: "Open", applied: "Applied", in_process: "In process", closed: "Closed",
};

export interface ImportPreview {
  sheet_names: string[]; sheet: string; headers: string[];
  suggested_mapping: string[]; sample_rows: string[][]; total_rows: number;
}
export interface ImportReport {
  imported: number; skipped_empty: number; by_status: Record<string, number>;
}
export interface HistoryEntry {
  id: number; job_id: number; event: string; detail: string; created_at: string;
}
