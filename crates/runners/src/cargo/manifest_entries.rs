//! `manifest_entries`: a Cargo.toml read by lines, shared by `package_lib` and `package_name` so both stop at the same
//! doubts.
//!
//! No sibling unit tests: `package_lib_tests.rs` and `package_name_tests.rs` prove it through both callers.

/// The lines of the Cargo.toml text `manifest` as `(table, key, value)`, in order, each part trimmed and a `#` comment
/// cut off: a key line gives the table it sits in (empty at the top level) with its key and value, and a header line
/// (`[name]` or `[[name]]`) gives its table with an empty key and value. Other lines (blank, an array's `]`) give
/// nothing. The reading is by lines, without a TOML parser (no new dependency), so it gives None, unsure, for a line
/// it cannot read for certain: a multi-line string (`"""`, `'''`), which can hold a line that looks like a header or a
/// key, and a `[`-line that is not a plain header (a quoted name, an array's continuation).
pub(crate) fn manifest_entries(manifest: &str) -> Option<Vec<(String, String, String)>> {
    let mut table = String::new();
    let mut entries = Vec::new();
    for raw in manifest.lines() {
        if raw.contains("\"\"\"") || raw.contains("'''") {
            return None;
        }
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            table = header(line)?;
            entries.push((table.clone(), String::new(), String::new()));
        } else if let Some((key, value)) = line.split_once('=') {
            entries.push((table.clone(), key.trim().to_string(), value.trim().to_string()));
        }
    }
    Some(entries)
}

/// The name of the table a header line opens (`[name]` or `[[name]]`), or None when it is not a plain header: its name
/// holds a character a bare TOML key cannot (a quote, a comma), or is empty.
fn header(line: &str) -> Option<String> {
    let name = line.trim_start_matches('[').trim_end_matches(']').trim();
    let plain = |c: char| c.is_ascii_alphanumeric() || "_-. ".contains(c);
    (!name.is_empty() && name.chars().all(plain)).then(|| name.to_string())
}
