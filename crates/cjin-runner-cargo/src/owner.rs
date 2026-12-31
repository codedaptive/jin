use super::compilation::Compilation;
use crate::path_missing;
use cjin_tracer::Process;

pub(super) fn owner(units: &[Compilation], process: &Process) -> Result<Option<usize>, String> {
    let (image, _) = plain_path::canonical_or_named(&process.image, path_missing);
    if let Some(index) = units.iter().position(|u| u.message["target"]["kind"][0] == "custom-build" && u.image == image) {
        return Ok(Some(index));
    }
    if process.image.file_stem().is_none_or(|name| name != "rustc") {
        return Ok(None);
    }
    let candidates = || units.iter().enumerate().filter(|(_, u)| !u.fresh);
    let infos = process.paths.keys().filter(|p| p.extension().is_some_and(|ext| ext == "d"))
        .map(|p| plain_path::key_or_named(p, path_missing).0).collect::<Vec<_>>();
    let matches: Vec<_> = candidates().filter(|(_, u)| infos.iter().any(|p| u.owns(p))).collect();
    if matches.len() == 1 {
        return Ok(Some(matches[0].0));
    }
    Ok(matches.into_iter().find(|(_, u)| infos.iter().any(|p| p.parent() == u.image.parent() && u.owns(p))).map(|(i, _)| i))
}

#[cfg(test)]
#[path = "owner_tests.rs"]
mod tests;
