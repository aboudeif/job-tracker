//! Minimal .xlsx reader: values + row fill colours.
//! (Most spreadsheet crates drop fill colours, which this app needs to
//! recover job statuses from colour-coded tracker sheets.)

use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct Sheet {
    pub name: String,
    /// rows of cell text, dense (missing cells = "")
    pub rows: Vec<Vec<String>>,
    /// fill colour (ARGB hex) of the first styled cell in each row, if any
    pub row_fills: Vec<Option<String>>,
}

fn read_zip_entry(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<String> {
    let mut f = zip.by_name(name).ok()?;
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    Some(s)
}

fn attr(e: &quick_xml::events::BytesStart, key: &[u8]) -> Option<String> {
    e.attributes().flatten().find(|a| a.key.as_ref() == key)
        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
}

/// "BC12" -> (col 54 zero-based, row 12)
fn cell_ref(r: &str) -> (usize, usize) {
    let mut col = 0usize;
    let mut row = 0usize;
    for ch in r.chars() {
        if ch.is_ascii_alphabetic() {
            col = col * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
        } else if ch.is_ascii_digit() {
            row = row * 10 + (ch as usize - '0' as usize);
        }
    }
    (col.saturating_sub(1), row)
}

fn parse_shared_strings(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    let mut in_t = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"si" => cur = Some(String::new()),
                b"t" => in_t = true,
                _ => {}
            },
            Ok(Event::Text(t)) => {
                if in_t {
                    if let Some(c) = &mut cur {
                        c.push_str(&t.unescape().unwrap_or_default());
                    }
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"t" => in_t = false,
                b"si" => out.push(cur.take().unwrap_or_default()),
                _ => {}
            },
            Ok(Event::Eof) => break,
            _ => {}
        }
    }
    out
}

/// Returns style-index -> fill ARGB (only for solid fills with an rgb colour).
fn parse_styles(xml: &str) -> HashMap<usize, String> {
    // fills: Vec<Option<rgb>>
    let mut fills: Vec<Option<String>> = Vec::new();
    let mut xfs_fill: Vec<usize> = Vec::new();
    let mut reader = Reader::from_str(xml);
    let mut section = "";
    let mut cur_fill: Option<String> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => match e.name().as_ref() {
                b"fills" => section = "fills",
                b"cellXfs" => section = "xfs",
                b"fill" if section == "fills" => cur_fill = None,
                b"fgColor" if section == "fills" => {
                    if let Some(rgb) = attr(&e, b"rgb") { cur_fill = Some(rgb); }
                }
                b"xf" if section == "xfs" => {
                    let fid = attr(&e, b"fillId").and_then(|v| v.parse().ok()).unwrap_or(0);
                    xfs_fill.push(fid);
                }
                _ => {}
            },
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"fill" if section == "fills" => fills.push(cur_fill.take()),
                b"fills" | b"cellXfs" => section = "",
                _ => {}
            },
            Ok(Event::Eof) => break,
            _ => {}
        }
    }
    let mut map = HashMap::new();
    for (i, fid) in xfs_fill.iter().enumerate() {
        if let Some(Some(rgb)) = fills.get(*fid) {
            // ignore the two built-in fills (none / gray125 have no rgb anyway)
            map.insert(i, rgb.clone());
        }
    }
    map
}

fn parse_sheet(xml: &str, shared: &[String], styles: &HashMap<usize, String>) -> (Vec<Vec<String>>, Vec<Option<String>>) {
    let mut reader = Reader::from_str(xml);
    let mut rows_map: HashMap<usize, Vec<String>> = HashMap::new();
    let mut fills_map: HashMap<usize, String> = HashMap::new();
    let mut cur_row = 0usize;
    let mut cur_col = 0usize;
    let mut cur_type = String::new();
    let mut cur_text = String::new();
    let mut in_v = false;
    let mut in_is_t = false;
    let mut max_row = 0usize;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"row" => {
                    cur_row = attr(&e, b"r").and_then(|v| v.parse().ok()).unwrap_or(cur_row + 1);
                    max_row = max_row.max(cur_row);
                }
                b"c" => {
                    if let Some(r) = attr(&e, b"r") {
                        let (c, row) = cell_ref(&r);
                        cur_col = c;
                        if row > 0 { cur_row = row; max_row = max_row.max(row); }
                    }
                    cur_type = attr(&e, b"t").unwrap_or_default();
                    cur_text.clear();
                    if let Some(s) = attr(&e, b"s").and_then(|v| v.parse::<usize>().ok()) {
                        if let Some(rgb) = styles.get(&s) {
                            fills_map.entry(cur_row).or_insert_with(|| rgb.clone());
                        }
                    }
                }
                b"v" => in_v = true,
                b"t" => in_is_t = true,
                _ => {}
            },
            Ok(Event::Text(t)) => {
                if in_v || in_is_t {
                    cur_text.push_str(&t.unescape().unwrap_or_default());
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"v" => in_v = false,
                b"t" => in_is_t = false,
                b"c" => {
                    let value = if cur_type == "s" {
                        cur_text.trim().parse::<usize>().ok()
                            .and_then(|i| shared.get(i).cloned()).unwrap_or_default()
                    } else {
                        cur_text.clone()
                    };
                    let row = rows_map.entry(cur_row).or_default();
                    if row.len() <= cur_col { row.resize(cur_col + 1, String::new()); }
                    row[cur_col] = value;
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            _ => {}
        }
    }
    let mut rows = Vec::new();
    let mut fills = Vec::new();
    for r in 1..=max_row {
        rows.push(rows_map.remove(&r).unwrap_or_default());
        fills.push(fills_map.remove(&r));
    }
    (rows, fills)
}

/// Read all sheets of an .xlsx file.
pub fn read_xlsx(path: &Path) -> Result<Vec<Sheet>> {
    let file = std::fs::File::open(path)
        .with_context(|| format!("cannot open {}", path.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("not a valid .xlsx (zip) file")?;

    let shared = read_zip_entry(&mut zip, "xl/sharedStrings.xml")
        .map(|x| parse_shared_strings(&x)).unwrap_or_default();
    let styles = read_zip_entry(&mut zip, "xl/styles.xml")
        .map(|x| parse_styles(&x)).unwrap_or_default();

    // workbook.xml: sheet name -> r:id ; workbook.xml.rels: r:id -> target
    let workbook = read_zip_entry(&mut zip, "xl/workbook.xml").unwrap_or_default();
    let rels = read_zip_entry(&mut zip, "xl/_rels/workbook.xml.rels").unwrap_or_default();
    let mut rel_map: HashMap<String, String> = HashMap::new();
    {
        let mut reader = Reader::from_str(&rels);
        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.name().as_ref() == b"Relationship" => {
                    if let (Some(id), Some(target)) = (attr(&e, b"Id"), attr(&e, b"Target")) {
                        rel_map.insert(id, target);
                    }
                }
                Ok(Event::Eof) => break,
                _ => {}
            }
        }
    }
    let mut sheet_defs: Vec<(String, String)> = Vec::new();
    {
        let mut reader = Reader::from_str(&workbook);
        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.name().as_ref() == b"sheet" => {
                    let name = attr(&e, b"name").unwrap_or_default();
                    let rid = attr(&e, b"r:id").unwrap_or_default();
                    sheet_defs.push((name, rid));
                }
                Ok(Event::Eof) => break,
                _ => {}
            }
        }
    }

    let mut sheets = Vec::new();
    for (i, (name, rid)) in sheet_defs.iter().enumerate() {
        let target = rel_map.get(rid).cloned()
            .unwrap_or_else(|| format!("worksheets/sheet{}.xml", i + 1));
        let entry = if target.starts_with('/') {
            target.trim_start_matches('/').to_string()
        } else if target.starts_with("xl/") {
            target.clone()
        } else {
            format!("xl/{target}")
        };
        if let Some(xml) = read_zip_entry(&mut zip, &entry) {
            let (rows, row_fills) = parse_sheet(&xml, &shared, &styles);
            sheets.push(Sheet { name: name.clone(), rows, row_fills });
        }
    }
    if sheets.is_empty() {
        anyhow::bail!("no sheets found in {}", path.display());
    }
    Ok(sheets)
}
