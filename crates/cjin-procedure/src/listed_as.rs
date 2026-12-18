use crate::Known;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::Runner;

pub fn listed_as(case: &TestCase, file: &str, runner: &dyn Runner) -> Known {
    match &case.kind {
        TestKind::Cargo { kind, .. } if kind == "doc" => Known::Product,
        TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin" => {
            if runner.is_test_module(file) { Known::Refused } else { Known::Product }
        }
        _ => Known::Refused,
    }
}
