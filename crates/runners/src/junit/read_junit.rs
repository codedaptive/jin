use std::io::BufRead;

use super::testcase_entry::testcase_entry;
use super::xml_event::XmlEvent;
use super::xml_events::xml_events;
use crate::TestEntry;

/// One `<testcase>` being read: its attributes, the events inside it so far, and how many elements are open in it,
/// itself included.
struct Case {
    attrs: Vec<(String, String)>,
    body: Vec<XmlEvent>,
    depth: usize,
}

/// What `read_junit` has taken from the events so far.
#[derive(Default)]
struct Cases {
    root_seen: bool,
    case: Option<Case>,
    entries: Vec<TestEntry>,
    /// The first error in what the file says (another root, a testcase with no name). It is given only once the
    /// whole file has read as well-formed XML, since an error in the XML comes first.
    error: Option<String>,
}

/// The test entries of a JUnit XML results file read from `reader`, one per `<testcase>` in document order, wherever
/// it sits under the root (testsuites may nest). The root must be `<testsuites>` or `<testsuite>`. An empty file, a
/// file that is not well-formed XML or cannot be read, another root or a testcase with no name is an error giving
/// the reason (spec s10: results that cannot be read prove nothing). The file is read once, one token at a time; of
/// its events only those of the one testcase being read are held.
pub fn read_junit(reader: impl BufRead) -> Result<Vec<TestEntry>, String> {
    let mut cases = Cases::default();
    xml_events(reader, |event| cases.take(event))?;
    match cases.error {
        Some(error) => Err(error),
        None => Ok(cases.entries),
    }
}

impl Cases {
    /// Takes the next event: the first is the root's open tag; a testcase's events are held until its close.
    fn take(&mut self, event: XmlEvent) {
        if self.error.is_some() {
            return;
        }
        if !self.root_seen {
            self.root_seen = true;
            if let XmlEvent::Open { name, .. } = &event {
                if name != "testsuites" && name != "testsuite" {
                    let root = format!("the results file's root element is <{name}>, not <testsuites> or <testsuite>");
                    self.error = Some(root);
                }
            }
            return;
        }
        let Some(mut case) = self.case.take() else {
            if let XmlEvent::Open { name, attrs } = event {
                if name == "testcase" {
                    self.case = Some(Case { attrs, body: Vec::new(), depth: 1 });
                }
            }
            return;
        };
        match &event {
            XmlEvent::Open { .. } => case.depth += 1,
            XmlEvent::Close { .. } => case.depth -= 1,
            XmlEvent::Text(_) => {}
        }
        if case.depth > 0 {
            case.body.push(event);
            self.case = Some(case);
            return;
        }
        match testcase_entry(&case.attrs, &case.body) {
            Ok(entry) => self.entries.push(entry),
            Err(error) => self.error = Some(error),
        }
    }
}
