use crate::{git_failure::git_failure, stop_kind_now::stop_kind_now};
use cjin_runner::RunFault;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn blobs(top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, RunFault> {
    let what = "git cat-file --batch";
    if let Some(kind) = cjin_runner::launch_refused() {
        return Err(cjin_runner::stopped_fault(kind, what));
    }
    let mut wanted: Vec<&String> = ids.iter().filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit())).collect();
    wanted.sort();
    wanted.dedup();
    if wanted.is_empty() {
        return Ok(BTreeMap::new());
    }
    let asked: String = wanted.iter().map(|id| format!("{id}\n")).collect();
    let output = cjin_runner::git_call(top, &["cat-file", "--batch"], Some(asked.into_bytes()))?;
    if let Some(error) = git_failure(what, stop_kind_now(cjin_runner::stop_requested(), cjin_runner::run_ended_by(true)), &output) {
        return Err(error);
    }
    let short = || RunFault::Failed("git cat-file --batch: its answer ended early".into());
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
