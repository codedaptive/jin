use crate::git_failure::git_failure;
use crate::run_git::run_git;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn blobs(top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop("git cat-file --batch"));
    }
    let mut wanted: Vec<&String> = ids.iter().filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit())).collect();
    wanted.sort();
    wanted.dedup();
    if wanted.is_empty() {
        return Ok(BTreeMap::new());
    }
    let asked: String = wanted.iter().map(|id| format!("{id}\n")).collect();
    let output = run_git(top, &["cat-file", "--batch"], Some(asked.into_bytes()))?;
    if !output.status.success() {
        let what = "git cat-file --batch";
        return Err(git_failure(
            what,
            output.status.code().is_none(),
            cjin_runner::stop_requested(),
            format!("{what}: {}", String::from_utf8_lossy(&output.stderr).trim()),
        ));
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
