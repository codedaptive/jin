use crate::Execution;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn interpreters(
    ctx: &Execution<'_>, run: &cjin_tracer::Traced, causes: &[&str], launched: &Path, tool_run: bool,
) -> BTreeSet<PathBuf> {
    let is_root = |process: &cjin_tracer::Process| !run.processes.contains_key(&process.parent);
    let started = run.processes.values()
        .filter(|process| !tool_run || !is_root(process))
        .map(|process| process.image.as_path());
    let untraced_root = tool_run && !run.processes.values().any(is_root);
    let own = |program: &Path| program == launched
        || launched.parent().is_none_or(|dir| dir.as_os_str().is_empty()) && program.file_name() == Some(launched.as_os_str());
    let unseen = causes.iter().map(|entry| {
        Path::new(cjin_tracer::protected_program(entry)
            .or_else(|| entry.rsplit_once(" (").map(|(program, _)| program)).unwrap_or(entry))
    }).filter(|program| !(untraced_root && own(program)));
    let built = [ctx.state];
    let copied = |image: &Path| ctx.tools.is_some_and(|tools| image.starts_with(tools));
    started.chain(unseen)
        .filter(|image| cjin_tracer::interpreter(image, ctx.evaluator.top(), if copied(image) { &[] } else { &built }))
        .map(Path::to_owned).collect()
}
