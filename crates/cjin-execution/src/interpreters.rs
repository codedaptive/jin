use crate::Execution;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn interpreters(
    ctx: &Execution<'_>, run: &cjin_tracer::Traced, launched: &Path, tool_run: bool, causes: &mut Vec<&str>,
) -> BTreeSet<PathBuf> {
    let is_root = |process: &cjin_tracer::Process| !run.processes.contains_key(&process.parent);
    let started = run.processes.values()
        .filter(|process| match run.processes.get(&process.parent) {
            None => !tool_run,
            Some(parent) => !launcher_continuation(&parent.image, &process.image),
        })
        .map(|process| process.image.to_owned());
    let mut unseen: Vec<(&Path, &str)> = run.unseen.iter().map(|entry| {
        let program = cjin_tracer::protected_program(entry)
            .or_else(|| cjin_tracer::cannot_start_program(entry))
            .or_else(|| entry.rsplit_once(" (").map(|(program, _)| program)).unwrap_or(entry);
        (Path::new(program), entry.as_str())
    }).collect();
    if tool_run && !run.processes.values().any(is_root) {
        let exact = unseen.iter().position(|(program, _)| *program == launched);
        if let Some(index) = exact.or_else(|| unseen.iter().position(|(program, _)| own(program, launched))) {
            unseen.remove(index);
        }
    }
    let built = [ctx.state];
    let copied = |image: &Path| ctx.tools.is_some_and(|tools| image.starts_with(tools));
    let counts = |image: &Path| cjin_tracer::interpreter(image, ctx.evaluator.top(), if copied(image) { &[] } else { &built });
    let mut images: BTreeSet<PathBuf> = started.filter(|image| counts(image)).collect();
    for (image, entry) in unseen.into_iter().filter(|(image, _)| counts(image)) {
        images.insert(image.to_owned());
        if cjin_tracer::cannot_start_program(entry).is_some() { continue; }
        if let Some(index) = causes.iter().position(|cause| *cause == entry) {
            causes.remove(index);
        }
    }
    images
}

fn launcher_continuation(parent: &Path, child: &Path) -> bool {
    let Some(scripts) = parent.parent() else { return false };
    let python = |image: &Path| image.file_name().is_some_and(|name| {
        name.to_string_lossy().to_ascii_lowercase().starts_with("python")
            && cjin_tracer::interpreter(Path::new(name), Path::new(""), &[])
    });
    scripts.file_name().is_some_and(|name| name.eq_ignore_ascii_case("Scripts"))
        && scripts.parent().is_some_and(|venv| !child.starts_with(venv))
        && python(parent) && python(child)
}

fn own(program: &Path, launched: &Path) -> bool {
    let name = |path: &Path| path.file_name().map(|name| {
        let name = name.to_string_lossy().to_ascii_lowercase();
        name.strip_suffix(".exe").map(str::to_owned).unwrap_or(name)
    });
    launched.parent().is_none_or(|dir| dir.as_os_str().is_empty()) && name(program) == name(launched)
}
