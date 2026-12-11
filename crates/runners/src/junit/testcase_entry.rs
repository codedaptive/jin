use super::close_index::close_index;
use super::xml_event::XmlEvent;
use crate::{TestEntry, TestOutcome};

/// The entry for one `<testcase>`, given its attributes and the events between its open and close tags.
///
/// The name is `{classname}.{name}` when `classname` is there and not empty, else `name`; a testcase with no `name`
/// is an error. A direct `<failure>` or `<error>` child makes it Failed, whatever else it holds; otherwise a direct
/// `<flakyFailure>` or `<flakyError>` child, surefire's record of a failed run before a rerun passed, makes it
/// Passed and flaky, its message and place read from the first such child as a failure's are; otherwise a direct
/// `<skipped>` child makes it Skipped, whatever its `type`: pytest writes an expected failure as
/// `<skipped type="pytest.xfail">`, and an xfail counts with the skipped; otherwise it Passed. Other children
/// (`<system-out>`, `<system-err>`, `<properties>`, and surefire's `<rerunFailure>` and `<rerunError>`, which it
/// writes beside a `<failure>` or `<error>`) say nothing about the outcome.
pub(crate) fn testcase_entry(attrs: &[(String, String)], body: &[XmlEvent]) -> Result<TestEntry, String> {
    let name = attr(attrs, "name").ok_or_else(|| "a <testcase> has no name attribute".to_string())?;
    let name = match attr(attrs, "classname") {
        Some(class) if !class.is_empty() => format!("{class}.{name}"),
        _ => name.to_string(),
    };
    let mut skipped = false;
    let mut flaky = None;
    let mut index = 0;
    while index < body.len() {
        let XmlEvent::Open { name: tag, attrs: child } = &body[index] else {
            index += 1;
            continue;
        };
        let close = close_index(body, index);
        match tag.as_str() {
            "failure" | "error" => return Ok(failed_entry(name, attrs, child, &body[index + 1..close])),
            "flakyFailure" | "flakyError" if flaky.is_none() => flaky = Some((child, &body[index + 1..close])),
            "skipped" => skipped = true,
            _ => {}
        }
        index = close + 1;
    }
    if let Some((child, text)) = flaky {
        return Ok(TestEntry { outcome: TestOutcome::Passed, flaky: true, ..failed_entry(name, attrs, child, text) });
    }
    let outcome = if skipped { TestOutcome::Skipped } else { TestOutcome::Passed };
    Ok(TestEntry::new(name, outcome))
}

/// A Failed entry. The message is the failure's `message` attribute when it has words in it, else the first
/// non-empty line of its text, trimmed. The place is the testcase's `file:line`, or `file` alone with no `line`, as
/// the file wrote them (`read_exited` turns its `\` into `/` on Windows).
fn failed_entry(
    name: String,
    case: &[(String, String)],
    failure: &[(String, String)],
    text: &[XmlEvent],
) -> TestEntry {
    let message = attr(failure, "message")
        .filter(|message| !message.trim().is_empty())
        .map(str::to_string)
        .or_else(|| first_line(text));
    let place = match (attr(case, "file").filter(|file| !file.is_empty()), attr(case, "line")) {
        (Some(file), Some(line)) => Some(format!("{file}:{line}")),
        (Some(file), None) => Some(file.to_string()),
        (None, _) => None,
    };
    TestEntry { name, outcome: TestOutcome::Failed, place, message, flaky: false }
}

fn first_line(events: &[XmlEvent]) -> Option<String> {
    let text: String = events
        .iter()
        .filter_map(|event| match event {
            XmlEvent::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    text.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_string)
}

fn attr<'a>(attrs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    attrs.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str())
}
