use cjin_cases::ToolFault;
use std::path::Path;

#[cfg(test)]
#[path = "left_out_member_tests.rs"]
mod tests;

pub(crate) fn left_out_member(error: &str, top: &Path, exists: impl Fn(&Path) -> bool, met: std::time::Instant) -> Option<cjin_runner::MetFault> {
    error.lines().find_map(|line| {
        let (_, tail) = line.split_once("failed to load manifest for workspace member `")?;
        let (folder, _) = tail.split_once('`')?;
        let folder = Path::new(folder);
        let relative = folder.strip_prefix(top).ok()
            .or_else(|| folder.strip_prefix(top.canonicalize().ok()?).ok())?;
        if exists(&folder.join("Cargo.toml")) {
            return None;
        }
        let rel = relative.join("Cargo.toml").to_string_lossy().replace('\\', "/");
        Some(cjin_runner::MetFault {
            fault: ToolFault::new("left-out", format!("prove in a folder that holds it: {rel}")),
            cause: "this folder leaves out a member manifest of the Cargo workspace, so the workspace is left out".into(),
            met,
        })
    })
}
