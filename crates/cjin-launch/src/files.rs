//! Keep a test file's cases together in one run.
use super::Launch;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::TEST_DEADLINE;
use std::time::Duration;

/// The time a finished run takes to be saved, at most.
const SAVE: Duration = Duration::from_secs(1);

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

    /// The time the run of `unit` needs, saving included: the 30-second limit on each of its tests (ruling 52), which
    /// no run of it can pass, and the time a save takes. A stored duration is an estimate and cannot promise a bound
    /// (ruling 49).
    pub(super) fn need(&self, unit: &[&TestCase]) -> Duration {
        TEST_DEADLINE * unit.len().max(1) as u32 + SAVE
    }

    /// The time the first file run of `cases` needs (`need`), or none when there is no case.
    pub fn first_need(&self, cases: &[(TestCase, Vec<String>)]) -> Duration {
        let first: Vec<&TestCase> = cases.chunk_by(|a, b| self.together(&a.0, &b.0)).next().into_iter().flatten().map(|(case, _)| case).collect();
        if first.is_empty() { Duration::ZERO } else { self.need(&first) }
    }
}
