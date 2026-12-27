use super::{TestCase, TestRun};

pub(super) fn learned_cases<'a>(run: &TestRun, cases: &[&'a TestCase], names: &[&str]) -> Vec<&'a TestCase> {
    if run.fault.is_none() {
        return cases.to_vec();
    }
    cases.iter().copied()
        .zip(cjin_outcome::cargo_finished(&run.output, names).0)
        .filter_map(|(case, verdict)| verdict.map(|_| case))
        .collect()
}

#[cfg(test)]
#[path = "learned_cases_tests.rs"]
mod tests;
