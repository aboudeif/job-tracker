# Job Tracker

A free, open-source desktop app for tracking job applications — built for
people who keep their job search in a spreadsheet and want something faster
to search, filter and update, without giving up their sheet.

Your data stays on your machine in a local SQLite database. No account, no
cloud, no tracking.

![Job Tracker with demo data](docs/images/job-tracker-demo.png)

*Screenshot shows demo data (764 sample jobs), not real applications.*

## Download

Latest release: https://github.com/aboudeif/job-tracker/releases/latest

Windows installer, macOS disk images (Apple Silicon and Intel), and Linux
packages (.deb/.rpm/.AppImage) are attached to each release with a
`SHA256SUMS` file. Binaries are unsigned, so Windows SmartScreen and macOS
Gatekeeper will warn on first launch (Windows: "More info" -> "Run anyway";
macOS: right-click -> Open).

## Features

- **Import Excel (.xlsx) and CSV** with a preview and automatic column
  mapping (title, company, score, status, …). You can remap any column
  before importing.
- **Row colours become statuses.** If your sheet colour-codes rows, import
  understands them:
  - green `C6EFCE` = Applied
  - red `FFC7CE` = Closed / not suitable
  - light blue `DDEBF7` = In process
  - no colour = Open / undecided
- **Export Excel and CSV** any time, with the same status colours written
  back, plus a Legend sheet — so you can always return to a spreadsheet.
- **Blank Excel template** download for starting from scratch.
- Searchable, filterable, sortable job table (status, minimum score,
  score/date/deadline/company sorting).
- Job detail view, add/edit/delete, one-click status changes, and a
  per-job history log (created, status changes, edits).

## Tech

- [Tauri 2](https://tauri.app) (Rust backend, small native binary)
- React + TypeScript frontend (Vite)
- SQLite (bundled via rusqlite) — one local `jobs.db` file in the app
  data directory
- The core logic (storage, import, export) is a separate Rust crate
  (`crates/core`) with no GUI dependencies, so it builds and tests anywhere.

## Build from source

Prerequisites: [Rust](https://rustup.rs), Node.js 20+, and the
[Tauri system dependencies](https://tauri.app/start/prerequisites/) for
your OS (on Linux: WebKitGTK 4.1 and GTK 3 development libraries).

```sh
npm install
npm run tauri dev     # run in development
npm run tauri build   # produce installers/binaries in src-tauri/target/release/bundle
```

Core library tests (no GUI needed):

```sh
cargo test --workspace
```

## Roadmap

- Dashboard: totals, rejection rate, awaiting-reply, upcoming deadlines
- Deadline notifications
- Optional backup/sync of the database file

## License

[MIT](LICENSE) © Abdallah Aboudeif
