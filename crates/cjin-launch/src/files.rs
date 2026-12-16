//! Keep a test file's cases together in one run.
use super::Launch;
use cjin_cases::{TestCase, TestKind};
use std::time::Duration;

/// The most tests one run is given: the names a runner passes on a command line are bounded whatever the size of a
/// file (ruling 86).
pub const TESTS_AT_ONCE: usize = 100;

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

    /// The runs `cases` are launched in: a file's tests together, at most `TESTS_AT_ONCE` to a run (ruling 86). Under
    /// the invocation's bound, a test with no stored duration runs alone unless its runner enforces per-test limits on
    /// a grouped run (`own_limits`: Swift), so a test that cannot finish inside its own limit becomes its error instead
    /// of holding the rest past the bound (ruling 88).
    pub(super) fn units<'c>(&self, cases: &'c [(TestCase, Vec<String>)]) -> Vec<Vec<&'c TestCase>> {
        let bounded = cjin_runner::deadline().is_some();
        let timed = |case: &TestCase| !bounded || own_limits(case) || self.durations.contains_key(&case.id);
        cases.chunk_by(|a, b| self.together(&a.0, &b.0) && timed(&a.0) && timed(&b.0))
            .flat_map(|chunk| chunk.chunks(TESTS_AT_ONCE))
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

pub(super) fn own_limits(case: &TestCase) -> bool {
    matches!(case.kind, TestKind::Swift { .. })
}
