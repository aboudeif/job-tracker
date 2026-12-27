import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  emptyJob, FIELDS, HistoryEntry, ImportPreview, ImportReport, Job, Status, STATUS_LABEL,
} from "./types";

const inTauri = "__TAURI_INTERNALS__" in window;

export default function App() {
  const [jobs, setJobs] = useState<Job[]>([]);
  const [query, setQuery] = useState("");
  const [status, setStatus] = useState<string>("");
  const [minScore, setMinScore] = useState("");
  const [sortBy, setSortBy] = useState("score");
  const [desc, setDesc] = useState(true);
  const [selected, setSelected] = useState<Job | null>(null);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [editing, setEditing] = useState<Job | null>(null);
  const [msg, setMsg] = useState("");
  const [imp, setImp] = useState<{ path: string; preview: ImportPreview; mapping: string[] } | null>(null);
  const [counts, setCounts] = useState<[string, number][]>([]);

  const reload = useCallback(async () => {
    if (!inTauri) return;
    const filter = {
      query: query || null, status: status || null,
      min_score: minScore ? Number(minScore) : null,
      sort_by: sortBy, descending: desc,
    };
    setJobs(await invoke<Job[]>("list_jobs", { filter }));
    setCounts(await invoke<[string, number][]>("counts_by_status"));
  }, [query, status, minScore, sortBy, desc]);

  useEffect(() => { reload().catch((e) => setMsg(String(e))); }, [reload]);

  useEffect(() => {
    if (selected?.id != null && inTauri) {
      invoke<HistoryEntry[]>("job_history", { id: selected.id }).then(setHistory).catch(() => {});
    } else setHistory([]);
  }, [selected]);

  useEffect(() => {
    if (!editing && !imp) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setEditing(null);
        setImp(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [editing, imp]);

  const total = useMemo(() => counts.reduce((a, [, n]) => a + n, 0), [counts]);

  async function doImport() {
    const path = await open({ filters: [{ name: "Spreadsheet", extensions: ["xlsx", "csv", "tsv"] }] });
    if (typeof path !== "string") return;
    const preview = await invoke<ImportPreview>("import_preview", { path, sheet: null });
    setImp({ path, preview, mapping: [...preview.suggested_mapping] });
  }

  async function commitImport() {
    if (!imp) return;
    const r = await invoke<ImportReport>("import_commit", {
      path: imp.path, sheet: imp.preview.sheet, mapping: imp.mapping,
    });
    setImp(null);
    setMsg(`Imported ${r.imported} jobs (${Object.entries(r.by_status)
      .map(([k, v]) => `${k}: ${v}`).join(", ")}).`);
    reload();
  }

  async function doExport(format: "xlsx" | "csv") {
    const path = await save({ defaultPath: `job-applications.${format}` });
    if (!path) return;
    const n = await invoke<number>("export_jobs", { path, format });
    setMsg(`Exported ${n} jobs to ${path}`);
  }

  async function doTemplate() {
    const path = await save({ defaultPath: "job-tracker-template.xlsx" });
    if (!path) return;
    await invoke("export_template", { path });
    setMsg(`Template saved to ${path}`);
  }

  async function saveJob(job: Job) {
    await invoke<number>("save_job", { job });
    setEditing(null); setSelected(null); reload();
  }

  async function setJobStatus(job: Job, s: Status) {
    await invoke("save_job", { job: { ...job, status: s } });
    setSelected({ ...job, status: s }); reload();
  }

  if (!inTauri) {
    return <main className="pad"><h1>Job Tracker</h1>
      <p>Run inside the Tauri desktop app (<code>npm run tauri dev</code>).</p></main>;
  }

  return (
    <main>
      <header>
        <div>
          <h1>Job Tracker</h1>
          <span className="muted">{total} jobs tracked</span>
        </div>
        <div className="spacer" />
        <button onClick={doImport}>Import Excel/CSV</button>
        <button onClick={() => doExport("xlsx")}>Export Excel</button>
        <button onClick={() => doExport("csv")}>Export CSV</button>
        <button onClick={doTemplate}>Blank template</button>
        <button className="primary" onClick={() => setEditing(emptyJob())}>+ Add job</button>
      </header>

      <section className="filters" aria-label="Job filters">
        <input aria-label="Search jobs" placeholder="Search title, company, stack, location…" value={query}
          onChange={(e) => setQuery(e.target.value)} />
        <select aria-label="Filter by status" value={status} onChange={(e) => setStatus(e.target.value)}>
          <option value="">All statuses</option>
          {(Object.keys(STATUS_LABEL) as Status[]).map((s) =>
            <option key={s} value={s}>{STATUS_LABEL[s]}</option>)}
        </select>
        <input aria-label="Minimum suitability score" type="number" min="0" max="100"
          placeholder="Min score" value={minScore}
          onChange={(e) => setMinScore(e.target.value)} style={{ width: 112 }} />
        <select aria-label="Sort jobs" value={sortBy} onChange={(e) => setSortBy(e.target.value)}>
          <option value="score">Sort: score</option>
          <option value="date_found">Sort: date found</option>
          <option value="deadline">Sort: deadline</option>
          <option value="company">Sort: company</option>
          <option value="updated_at">Sort: updated</option>
        </select>
        <button aria-label={desc ? "Sort descending" : "Sort ascending"}
          onClick={() => setDesc(!desc)}>{desc ? "↓ Desc" : "↑ Asc"}</button>
        <span className="muted" aria-live="polite">{jobs.length} shown</span>
      </section>

      <nav className="statusSummary" aria-label="Jobs by status">
        <span><strong>{total}</strong> Total</span>
        {counts.map(([s, n]) => (
          <span key={s}><strong>{n}</strong> {STATUS_LABEL[s as Status] ?? s}</span>
        ))}
      </nav>

      {msg && <p className="msg" role="status">{msg}
        <button aria-label="Dismiss notification" onClick={() => setMsg("")}>×</button></p>}

      <div className="layout">
        <div className="tableWrap">
          <table>
            <thead><tr>
              <th scope="col">Score</th><th scope="col">Job title</th><th scope="col">Company</th>
              <th scope="col">Location</th><th scope="col">Status</th>
              <th scope="col">Deadline</th><th scope="col">Applied</th>
            </tr></thead>
            <tbody>
              {jobs.map((j) => (
                <tr key={j.id} className={`row-${j.status} ${selected?.id === j.id ? "sel" : ""}`}
                  tabIndex={0} aria-selected={selected?.id === j.id}
                  onClick={() => setSelected(j)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      setSelected(j);
                    }
                  }}>
                  <td>{j.score ?? "—"}</td><td className="jobTitleCell">{j.title || "Untitled role"}</td>
                  <td>{j.company || "—"}</td><td>{j.location || "—"}</td>
                  <td><span className={`statusTag status-${j.status}`}>{STATUS_LABEL[j.status]}</span></td>
                  <td>{j.deadline || "—"}</td><td>{j.application_date || "—"}</td>
                </tr>
              ))}
              {jobs.length === 0 && (
                <tr><td colSpan={7} className="emptyState">
                  No jobs match these filters. Try changing your search or status filter.
                </td></tr>
              )}
            </tbody>
          </table>
        </div>

        {selected && (
          <aside aria-label="Selected job details">
            <div className="detailHeading">
              <div><h2>{selected.title}</h2>
                <p className="muted">{selected.company} · {selected.location}</p></div>
              <button aria-label="Close job details" onClick={() => setSelected(null)}>×</button>
            </div>
            <div className="statusBtns" aria-label="Change job status">
              {(Object.keys(STATUS_LABEL) as Status[]).map((s) => (
                <button key={s} disabled={selected.status === s}
                  onClick={() => setJobStatus(selected, s)}>{STATUS_LABEL[s]}</button>
              ))}
            </div>
            {FIELDS.filter(([f]) => f !== "title" && f !== "company" && f !== "status")
              .map(([f, label]) => {
                const v = selected[f];
                if (v === "" || v == null) return null;
                return <p key={f}><strong>{label}:</strong>{" "}
                  {f === "application_link"
                    ? <a href={String(v)} target="_blank" rel="noreferrer">{String(v)}</a>
                    : String(v)}</p>;
              })}
            <div className="rowBtns">
              <button className="primary" onClick={() => setEditing({ ...selected })}>Edit</button>
              <button onClick={async () => {
                if (confirm("Delete this job?")) {
                  await invoke("delete_job", { id: selected.id });
                  setSelected(null); reload();
                }
              }}>Delete</button>
            </div>
            {history.length > 0 && <>
              <h3>History</h3>
              <ul>{history.map((h) => <li key={h.id}>{h.created_at} — {h.event} {h.detail}</li>)}</ul>
            </>}
          </aside>
        )}
      </div>

      {editing && (
        <div className="modal" role="presentation" onMouseDown={(e) => {
          if (e.target === e.currentTarget) setEditing(null);
        }}>
          <section className="card" role="dialog" aria-modal="true" aria-labelledby="job-form-title">
            <h2 id="job-form-title">{editing.id == null ? "Add job" : "Edit job"}</h2>
            <div className="form">
              {FIELDS.map(([f, label]) => (
                <label key={f}>{label}
                  {f === "status" ? (
                    <select value={editing.status}
                      onChange={(e) => setEditing({ ...editing, status: e.target.value as Status })}>
                      {(Object.keys(STATUS_LABEL) as Status[]).map((s) =>
                        <option key={s} value={s}>{STATUS_LABEL[s]}</option>)}
                    </select>
                  ) : f === "description" || f === "notes" || f === "why_matches"
                      || f === "missing_requirements" || f === "process_status" ? (
                    <textarea value={String(editing[f] ?? "")}
                      onChange={(e) => setEditing({ ...editing, [f]: e.target.value })} />
                  ) : (
                    <input type={f === "score" ? "number" : "text"}
                      value={String(editing[f] ?? "")}
                      onChange={(e) => setEditing({
                        ...editing,
                        [f]: f === "score"
                          ? (e.target.value === "" ? null : Number(e.target.value))
                          : e.target.value,
                      })} />
                  )}
                </label>
              ))}
            </div>
            <div className="rowBtns">
              <button className="primary" onClick={() => saveJob(editing)}>Save</button>
              <button onClick={() => setEditing(null)}>Cancel</button>
            </div>
          </section>
        </div>
      )}

      {imp && (
        <div className="modal" role="presentation" onMouseDown={(e) => {
          if (e.target === e.currentTarget) setImp(null);
        }}>
          <section className="card wide" role="dialog" aria-modal="true" aria-labelledby="import-title">
            <h2 id="import-title">Import — {imp.preview.sheet} ({imp.preview.total_rows} rows)</h2>
            <p className="muted">Check the column mapping. Excel row colours become
              statuses (green = applied, red = closed, blue = in process) unless a
              Status column is mapped.</p>
            <div className="tableWrap">
              <table>
                <thead><tr><th scope="col">Spreadsheet column</th><th scope="col">Maps to</th><th scope="col">Example</th></tr></thead>
                <tbody>
                  {imp.preview.headers.map((h, i) => (
                    <tr key={i}><td>{h || `(column ${i + 1})`}</td>
                      <td><select aria-label={`Map spreadsheet column ${h || i + 1}`}
                        value={imp.mapping[i]} onChange={(e) => {
                          const m = [...imp.mapping]; m[i] = e.target.value;
                          setImp({ ...imp, mapping: m });
                        }}>
                        <option value="">— ignore —</option>
                        {FIELDS.map(([f, label]) => <option key={f} value={f}>{label}</option>)}
                      </select></td>
                      <td className="muted">{imp.preview.sample_rows[0]?.[i] ?? ""}</td></tr>
                  ))}
                </tbody>
              </table>
            </div>
            <div className="rowBtns">
              <button className="primary" onClick={commitImport}>
                Import {imp.preview.total_rows} rows</button>
              <button onClick={() => setImp(null)}>Cancel</button>
            </div>
          </section>
        </div>
      )}
    </main>
  );
}
