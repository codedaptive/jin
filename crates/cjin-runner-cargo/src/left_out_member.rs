use cjin_cases::ToolFault;
use std::path::Path;

#[cfg(test)]
#[path = "left_out_member_tests.rs"]
mod tests;

pub(crate) fn left_out_member(error: &str, top: &Path, shape: impl Fn(&Path) -> read_regular::PathShape, met: std::time::Instant) -> Result<Option<cjin_runner::MetFault>, String> {
    for line in error.lines() {
        let Some((_, tail)) = line.split_once("failed to load manifest for workspace member `") else { continue };
        let Some((folder, _)) = tail.split_once('`') else { continue };
        let folder = Path::new(folder);
        let member = crate::cargo_path(folder, plain_path::canonical)?;
        let Ok(relative) = member.strip_prefix(crate::cargo_path(top, plain_path::canonical)?) else { continue };
        let manifest = folder.join("Cargo.toml");
        match shape(&manifest) {
            read_regular::PathShape::Absent => {}
            read_regular::PathShape::Special | read_regular::PathShape::Unreadable => {
                return Err(format!("unreadable {}", manifest.display()));
            }
            _ => continue,
        }
        let rel = relative.join("Cargo.toml").to_string_lossy().replace('\\', "/");
        return Ok(Some(cjin_runner::MetFault {
            fault: ToolFault::new("left-out", format!("prove in a folder that holds it: {rel}")),
            cause: "this folder leaves out a member manifest of the Cargo workspace, so the workspace is left out".into(),
            met,
        }));
    }
    Ok(None)
}
