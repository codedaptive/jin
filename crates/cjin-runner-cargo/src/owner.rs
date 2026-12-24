use super::compilation::Compilation;
use cjin_runner::resolved;
use cjin_tracer::Process;

pub(super) fn owner(units: &[Compilation], process: &Process) -> Option<usize> {
    let image = resolved(&process.image);
    if let Some(index) = units.iter().position(|u| u.message["target"]["kind"][0] == "custom-build" && u.image == image) {
        return Some(index);
    }
    if process.image.file_stem().is_none_or(|name| name != "rustc") {
        return None;
    }
    let candidates = || units.iter().enumerate().filter(|(_, u)| !u.fresh);
    let infos: Vec<_> = process.paths.keys().filter(|p| p.extension().is_some_and(|ext| ext == "d")).map(|p| resolved(p)).collect();
    let matches: Vec<_> = candidates().filter(|(_, u)| infos.iter().any(|p| u.owns(p))).collect();
    if matches.len() == 1 {
        return Some(matches[0].0);
    }
    matches.into_iter().find(|(_, u)| infos.iter().any(|p| p.parent() == u.image.parent() && u.owns(p))).map(|(i, _)| i)
}
