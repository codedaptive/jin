use cjin_runner::{Met, UnseenProgram};
use procio::UnseenWhy;
use std::collections::BTreeSet;

pub(crate) fn call_notes(
    runners: impl IntoIterator<Item = Vec<String>>,
    unseen: impl IntoIterator<Item = UnseenProgram>,
) -> Vec<String> {
    let mut notes = Vec::new();
    for line in runners.into_iter().flatten() {
        push_once(&mut notes, line);
    }

    let mut groups: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut protected = BTreeSet::new();
    for UnseenProgram { program, reason, met } in unseen {
        let Some(words) = reason_words(&reason) else {
            protected.insert(program);
            continue;
        };
        let place = match met {
            Met::Building { workspace } => format!("while building {workspace}"),
            Met::Listing { root } => format!("while listing {root}"),
            Met::Running { test } => format!("while running {test}"),
        };
        match groups.iter_mut().find(|(name, why, _)| name == &program && why == &words) {
            Some((_, _, places)) => push_once(places, place),
            None => groups.push((program, words, vec![place])),
        }
    }
    for (program, words, places) in groups {
        push_once(&mut notes, format!("the tracer could not see {program} ({words}) {}.", places.join(", ")));
    }
    if !protected.is_empty() {
        push_once(&mut notes, format!(
            "Programs the system protects from tracing ran untraced, as they are normally run: {}. \
             What they read while the tests ran was not observed; each test covers what it is built from.",
            protected.into_iter().collect::<Vec<_>>().join(", "),
        ));
    }
    notes
}

fn reason_words(reason: &UnseenWhy) -> Option<String> {
    match reason {
        UnseenWhy::NotInjected => Some("did not announce its start".into()),
        UnseenWhy::ReadLost => Some("reads lost".into()),
        UnseenWhy::CopyFailed(error) => Some(format!("its traced copy failed: {error}")),
        UnseenWhy::TracerCannotStart => Some("the tracer could not start".into()),
        UnseenWhy::Compat32 => Some("a 32-bit program".into()),
        UnseenWhy::Protected | UnseenWhy::TraceForbidden => None,
    }
}

fn push_once(lines: &mut Vec<String>, line: String) {
    if !lines.contains(&line) {
        lines.push(line);
    }
}
