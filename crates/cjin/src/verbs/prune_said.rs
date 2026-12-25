use super::finding_line::finding_line;
use cjin_store::Pruned;
use serde_json::json;
use std::path::PathBuf;

pub(super) fn prune_said(
    pruned: &Pruned, findings: &[String], json: bool, set_aside: Option<(PathBuf, PathBuf)>,
) -> String {
    let Pruned { results, receipts, outputs, bytes_before, bytes_after, vacuumed, vacuum_error } = pruned;
    if json {
        let error = serde_json::to_string(vacuum_error).unwrap_or_else(|_| "null".into());
        let set_aside = json!(set_aside.map(|(old, new)| json!({"old": old.to_string_lossy(), "new": new.to_string_lossy()})));
        let findings = serde_json::to_string(findings).unwrap_or_else(|_| "[]".into());
        return format!(
            "{{\"version\":1,\"results\":{results},\"receipts\":{receipts},\"outputs\":{outputs},\
             \"bytes_before\":{bytes_before},\"bytes_after\":{bytes_after},\"vacuumed\":{vacuumed},\"vacuum_error\":{error},\"set_aside\":{set_aside},\
             \"findings\":{findings}}}\n"
        );
    }
    let mut text = format!(
        "prune removed {results} results, {receipts} receipts and {outputs} outputs.\n\
         the store was {bytes_before} bytes and is now {bytes_after} bytes.\n"
    );
    match vacuum_error {
        None => text.push_str("it compacted the store's file.\n"),
        Some(reason) => text.push_str(&format!(
            "it did not compact the store's file ({reason}): the space removed stays inside the file for reuse, \
             so the store does not grow while it lasts.\n"
        )),
    }
    text.extend(findings.iter().map(|finding| finding_line(finding) + "\n"));
    text
}
