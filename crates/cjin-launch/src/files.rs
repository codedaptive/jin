use super::Launch;
use cjin_cases::{TestCase, TestKind};
use std::time::Duration;

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;

impl Launch {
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

    pub(super) fn together(&self, a: &TestCase, b: &TestCase) -> bool {
        self.unit(a) == self.unit(b)
    }

    pub(super) fn units<'c>(&self, cases: &'c [(TestCase, Vec<String>)]) -> Vec<Vec<&'c TestCase>> {
        cases.chunk_by(|a, b| self.together(&a.0, &b.0))
            .map(|chunk| chunk.iter().map(|(case, _)| case).collect()).collect()
    }

    /// The time the run of `unit` is expected to take (ruling 61): the sum of its tests' stored durations, nothing for
    /// a test with none. A file with no stored duration needs no time: it is launched whenever time remains. Jin
    /// never assumes the 30-second limit on each test.
    pub(super) fn need(&self, unit: &[&TestCase]) -> Duration {
        let ms: i64 = unit.iter().filter_map(|case| self.durations.get(&case.id)).sum();
        Duration::from_millis(ms.max(0) as u64)
    }

    /// The time the first file run of `cases` needs (`need`), or none when there is no case.
    pub fn first_need(&self, cases: &[(TestCase, Vec<String>)]) -> Duration {
        self.units(cases).first().map_or(Duration::ZERO, |first| self.need(first))
    }
}
