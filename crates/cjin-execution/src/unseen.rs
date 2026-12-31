use super::{Execution, IN_PLACE};
use cjin_rows::Row;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(super) fn unseen<'a>(
    ctx: &Execution<'_>,
    entries: &'a [String],
    created: &BTreeSet<PathBuf>,
    rows: &mut Vec<Row>,
    runner: &str,
    tests: &[String],
    doc_run: bool,
    notes: &mut Vec<String>,
) -> (Vec<&'a str>, Option<String>) {
    let mut unknown_inputs = false;
    let mut untraced = None;
    let mut causes = Vec::new();
    for entry in entries {
        if let Some(reason) = cjin_tracer::tracer_cannot_start(entry) {
            untraced.get_or_insert_with(|| format!(
                "{runner}: tracer could not start: {reason}; ran untraced, results cover every tracked file: {}",
                tests.join(", "),
            ));
            continue;
        }
        let not_injected = entry.strip_suffix(" (NotInjected)");
        if not_injected.or_else(|| entry.strip_suffix(" (Protected)"))
            .is_some_and(|path| std::path::Path::new(path).file_name() == Some("rustdoc".as_ref()))
        {
            unknown_inputs = true;
            continue;
        }
        if entry.ends_with(" (OriginUnknown)") {
            if !doc_run {
                continue;
            }
            unknown_inputs = true;
        }
        unknown_inputs |= doc_run && not_injected.or_else(|| entry.strip_suffix(" (ReadLost)"))
            .is_some_and(|path| std::path::Path::new(path).ancestors().any(|p| created.contains(p)));
        match compiler_tool(entry) {
            Some(path) if ctx.evaluator.private(std::path::Path::new(path))
                || ctx.evaluator.is_output(std::path::Path::new(path), created, ctx.tracked) => {}
            Some(path) => rows.push(ctx.evaluator.now(cjin_rows::OUT, path)),
            None => causes.push(entry.as_str()),
        }
    }
    if unknown_inputs {
        notes.push(format!("{} (inputs not known): results cover every tracked file", tests.join(", ")));
    }
    causes.sort_unstable();
    causes.dedup();
    (causes, untraced)
}

fn compiler_tool(unseen: &str) -> Option<&str> {
    let program = unseen.strip_suffix(" (Protected)")?;
    let name = std::path::Path::new(program).file_name()?.to_str()?;
    IN_PLACE.contains(&name).then_some(program)
}

#[cfg(test)]
#[path = "unseen_tests.rs"]
mod tests;
