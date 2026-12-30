use cjin_runner::{Ending, RunError, TestRun};

pub(crate) fn unkept_line<'a>(
    entries: impl IntoIterator<Item = (&'a str, Option<&'a Result<TestRun, RunError>>)>,
) -> Option<String> {
    let mut first = None;
    let mut ids = Vec::new();
    for (id, attempt) in entries {
        if let Some(Err(RunError { ending: Ending::Pending { unkept: Some(reason), .. }, kept, .. })) = attempt {
            first.get_or_insert((reason, id));
            if !matches!(kept.first(), Some(Some(_))) { ids.push(id.to_owned()); }
        }
    }
    let (reason, id) = first?;
    Some(reason.message(cjin_rows::Ran::Test { id, tests_left: &ids }))
}

#[cfg(test)]
#[path = "unkept_line_tests.rs"]
mod tests;
