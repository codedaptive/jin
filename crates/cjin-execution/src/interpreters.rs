use crate::Execution;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn interpreters(
    ctx: &Execution<'_>, run: &cjin_tracer::Traced, causes: &[&str], launched: &Path, tool_run: bool,
) -> BTreeSet<PathBuf> {
    let started = run.processes.values()
        .filter(|process| !tool_run || run.processes.contains_key(&process.parent))
        .map(|process| process.image.as_path());
    let unseen = causes.iter().filter_map(|entry| cjin_tracer::protected_program(entry)).map(Path::new)
        .filter(|program| !tool_run || *program != launched);
    let built = [ctx.state];
    let copied = |image: &Path| ctx.tools.is_some_and(|tools| image.starts_with(tools));
    started.chain(unseen)
        .filter(|image| cjin_tracer::interpreter(image, ctx.evaluator.top(), if copied(image) { &[] } else { &built }))
        .map(Path::to_owned).collect()
}
