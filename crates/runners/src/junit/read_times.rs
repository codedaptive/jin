use std::io::BufRead;

use super::testcase_entry::testcase_entry;
use super::xml_event::XmlEvent;
use super::xml_events::xml_events;
use crate::TestTime;

pub(crate) fn read_times(results: impl BufRead) -> Vec<TestTime> {
    let mut times = Vec::new();
    let read = xml_events(results, |event| {
        let XmlEvent::Open { name, attrs } = event else { return };
        if name != "testcase" {
            return;
        }
        let Some(seconds) = attrs
            .iter()
            .find(|(key, _)| key == "time")
            .and_then(|(_, value)| value.parse::<f64>().ok())
            .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        else {
            return;
        };
        if let Ok(entry) = testcase_entry(&attrs, &[]) {
            times.push(TestTime { name: entry.name, seconds });
        }
    });
    if read.is_err() {
        return Vec::new();
    }
    times
}
