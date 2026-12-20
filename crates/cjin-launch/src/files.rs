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

    fn unit(&self, case: &TestCase) -> (String, String, String) {
        let file = self.file(case);
        let target = match &case.kind {
            TestKind::Cargo { kind, .. } if kind == "doc" => return (case.runner.clone(), case.id.clone(), file),
            TestKind::Cargo { root, kind, target, .. } => format!("{root}/{kind}/{target}"),
            _ => String::new(),
        };
        let identity = if self.per_case.contains(&file) { case.id.clone() } else { file };
        (case.runner.clone(), target, identity)
    }

    pub(super) fn together(&self, a: &TestCase, b: &TestCase) -> bool {
        self.unit(a) == self.unit(b)
    }

    pub(super) fn units<'c>(&self, cases: &'c [(TestCase, Vec<String>)]) -> Vec<(usize, Vec<&'c TestCase>)> {
        let mut units = Vec::new();
        let mut start = 0;
        for chunk in cases.chunk_by(|a, b| self.together(&a.0, &b.0)) {
            units.push((start, chunk.iter().map(|(case, _)| case).collect::<Vec<_>>()));
            start += chunk.len();
        }
        let (mut units, mut rest): (Vec<_>, Vec<_>) =
            units.into_iter().partition(|(_, unit)| unit.iter().any(|case| self.first.contains(&case.id)));
        self.cheapest_first(&mut units);
        self.cheapest_first(&mut rest);
        units.extend(rest);
        units
    }

    fn cheapest_first(&self, units: &mut [(usize, Vec<&TestCase>)]) {
        if let Some((cheapest, _)) = units.iter().enumerate().min_by_key(|(_, (_, unit))| self.need(unit)) {
            units[..=cheapest].rotate_right(1);
        }
    }

    pub(super) fn need(&self, unit: &[&TestCase]) -> Duration {
        let ms: i64 = unit.iter().filter_map(|case| self.durations.get(&case.id)).sum();
        Duration::from_millis(ms.max(0) as u64)
    }

    pub fn first_need(&self, cases: &[(TestCase, Vec<String>)]) -> Duration {
        self.least_need(cases)
    }
}
