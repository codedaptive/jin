use super::close_index::close_index;
use super::testcase_entry::testcase_entry;
use super::xml_event::XmlEvent;
use super::xml_events::xml_events;
use crate::TestEntry;

/// The test entries of a JUnit XML results file's text, one per `<testcase>` in document order, wherever it sits
/// under the root (testsuites may nest). The root must be `<testsuites>` or `<testsuite>`. Empty text, text that
/// is not well-formed XML, another root or a testcase with no name is an error giving the reason (spec s10: results
/// that cannot be read prove nothing).
pub fn read_junit(text: &str) -> Result<Vec<TestEntry>, String> {
    if text.trim().is_empty() {
        return Err("the results file is empty".to_string());
    }
    let events = xml_events(text)?;
    match events.first() {
        Some(XmlEvent::Open { name, .. }) if name == "testsuites" || name == "testsuite" => {}
        Some(XmlEvent::Open { name, .. }) => {
            return Err(format!("the results file's root element is <{name}>, not <testsuites> or <testsuite>"))
        }
        _ => return Err("the results file has no root element".to_string()),
    }
    let mut entries = Vec::new();
    let mut index = 0;
    while index < events.len() {
        match &events[index] {
            XmlEvent::Open { name, attrs } if name == "testcase" => {
                let close = close_index(&events, index);
                entries.push(testcase_entry(attrs, &events[index + 1..close])?);
                index = close + 1;
            }
            _ => index += 1,
        }
    }
    Ok(entries)
}
