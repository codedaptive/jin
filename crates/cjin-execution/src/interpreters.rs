use crate::Execution;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn interpreters(
    ctx: &Execution<'_>, run: &cjin_tracer::Traced, launched: &Path, tool_run: bool,
) -> BTreeSet<PathBuf> {
    let is_root = |process: &cjin_tracer::Process| !run.processes.contains_key(&process.parent);
    let started = run.processes.values()
        .filter(|process| !tool_run || !is_root(process))
        .map(|process| process.image.to_owned());
    let mut unseen: Vec<PathBuf> = run.unseen.iter().map(|entry| {
        PathBuf::from(cjin_tracer::protected_program(entry)
            .or_else(|| entry.rsplit_once(" (").map(|(program, _)| program)).unwrap_or(entry))
    }).collect();
    if tool_run && !run.processes.values().any(is_root) {
        if let Some(index) = unseen.iter().position(|program| own(program, launched)) {
            unseen.remove(index);
        }
    }
    let built = [ctx.state];
    let copied = |image: &Path| ctx.tools.is_some_and(|tools| image.starts_with(tools));
    started.chain(unseen)
        .filter(|image| cjin_tracer::interpreter(image, ctx.evaluator.top(), if copied(image) { &[] } else { &built }))
        .collect()
}

fn own(program: &Path, launched: &Path) -> bool {
    let name = |path: &Path| path.file_name().map(|name| {
        let name = name.to_string_lossy().to_ascii_lowercase();
        name.strip_suffix(".exe").map(str::to_owned).unwrap_or(name)
    });
    program == launched || launched.parent().is_none_or(|dir| dir.as_os_str().is_empty()) && name(program) == name(launched)
}
