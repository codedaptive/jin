use cjin_runner::{Ending, RunError, TestRun};

pub(crate) fn unkept_line<'a>(
    entries: impl IntoIterator<Item = (&'a str, Option<&'a Result<TestRun, RunError>>)>,
) -> Option<String> {
    let mut changed = None;
    let mut ids = Vec::new();
    for (id, attempt) in entries {
        if let Some(Err(RunError { ending: Ending::Pending { changed: Some(file), .. }, .. })) = attempt {
            changed.get_or_insert(file);
            ids.push(id);
        }
    }
    let file = changed?;
    Some(format!("{file} changed while a run ran, so it is not kept; tests left: {} ({}).", ids.join(", "), ids.len()))
}

#[cfg(test)]
#[path = "unkept_line_tests.rs"]
mod tests;
