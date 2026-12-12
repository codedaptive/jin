use std::collections::HashMap;

use super::binary_header::binary_header;
use super::libtest_section::LibtestSection;
use crate::text::RunLog;

impl LibtestSection {
    pub(crate) fn binary_counts(log: &RunLog<'_>) -> HashMap<String, (u64, u64)> {
        let mut totals = HashMap::new();
        let mut add = |binary: String, stretch: Self| {
            if let Some((passed, failed)) = stretch.summary {
                let counts = totals.entry(binary).or_insert((0, 0));
                counts.0 += passed;
                counts.1 += failed;
            }
        };
        let mut binary = String::new();
        let mut stretch = Self::default();
        for (at, line) in log.plain_lines().enumerate() {
            if let Some(header) = binary_header(&line) {
                add(binary, stretch);
                binary = header;
                stretch = Self::default();
            } else {
                stretch.read(&line, at);
            }
        }
        add(binary, stretch);
        totals
    }
}
