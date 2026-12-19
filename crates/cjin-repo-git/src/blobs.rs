use crate::git_failure::git_failure;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn blobs(top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let what = "git cat-file --batch";
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop(what));
    }
    let mut wanted: Vec<&String> = ids.iter().filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit())).collect();
    wanted.sort();
    wanted.dedup();
    if wanted.is_empty() {
        return Ok(BTreeMap::new());
    }
    let asked: String = wanted.iter().map(|id| format!("{id}\n")).collect();
    let args = &["cat-file", "--batch"];
    let output = cjin_runner::git_call(top, args, Some(asked.into_bytes()))?;
    if let Some(error) = git_failure(what, args, cjin_runner::stop_requested(), &output) {
        return Err(error);
    }
    let short = || "git cat-file --batch: its answer ended early".to_string();
    let mut out = BTreeMap::new();
    let mut rest = output.stdout.as_slice();
    for id in &wanted {
        let end = rest.iter().position(|b| *b == b'\n').ok_or_else(short)?;
        let header = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        let parts: Vec<&str> = header.split_whitespace().collect();
        let [_, kind, size] = parts.as_slice() else { continue };
        let size: usize = size.parse().map_err(|_| short())?;
        if rest.len() < size + 1 {
            return Err(short());
        }
        if *kind == "blob" {
            out.insert((*id).clone(), rest[..size].to_vec());
        }
        rest = &rest[size + 1..];
    }
    Ok(out)
}
