//! Keep a recording file intact across worker and batch boundaries.
use super::Batch;
use cjin_cases::{TestCase, TestKind};

impl Batch {
    pub(super) fn file(&self, case: &TestCase) -> String {
        self.files.get(&case.id).cloned().unwrap_or_else(|| case.file())
    }

    /// A source cannot cross a runner or binary boundary. Rustdoc has a separate selector.
    fn unit(&self, case: &TestCase) -> (String, String, String) {
        let file = self.file(case);
        let target = match &case.kind {
            TestKind::Cargo { kind, .. } if kind == "doc" => return (case.runner.clone(), case.id.clone(), file),
            TestKind::Cargo { root, kind, target, .. } => format!("{root}/{kind}/{target}"),
            _ => String::new(),
        };
        let identity = if self.per_case.contains(&file) || self.candidates.contains(&file) { case.id.clone() } else { file };
        (case.runner.clone(), target, identity)
    }

    /// Keep first occurrence order when a plugin or an inline module interleaves files.
    /// Stop before a split file. A single oversized recording unit gets its own batch.
    pub fn recording_prefix(&self, cases: &mut [(TestCase, Vec<String>)], estimates: &mut [i64], jobs: usize) -> usize {
        let mut positions = std::collections::BTreeMap::new();
        let mut sizes = Vec::new();
        let mut order = Vec::new();
        for (index, (case, _)) in cases.iter().enumerate() {
            let position = *positions.entry(self.unit(case)).or_insert_with(|| {
                sizes.push(0);
                sizes.len() - 1
            });
            sizes[position] += 1;
            order.push((position, index));
        }
        order.sort_unstable();
        let mut destinations = vec![0; cases.len()];
        for (dest, (_, source)) in order.into_iter().enumerate() { destinations[source] = dest; }
        for i in 0..cases.len() {
            while destinations[i] != i {
                let to = destinations[i];
                cases.swap(i, to);
                estimates.swap(i, to);
                destinations.swap(i, to);
            }
        }
        let fit = cjin_limits::fitting_wide(estimates, jobs);
        let mut end = 0;
        for size in sizes {
            if end > 0 && end + size > fit { break; }
            end += size;
        }
        end
    }

    pub(super) fn together(&self, a: &TestCase, b: &TestCase) -> bool {
        self.unit(a) == self.unit(b)
    }
}
