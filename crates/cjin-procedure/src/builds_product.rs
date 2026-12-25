use cjin_cases::{TestCase, TestKind};

pub(crate) fn builds_product(case: &TestCase) -> bool {
    matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin")
}
