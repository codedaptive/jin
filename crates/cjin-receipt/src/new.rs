use crate::{HeldTest, Receipt};

impl Receipt {
    /// Each child supplies its id and outcome. Every test and child must pass.
    pub fn new(
        node: String,
        level: String,
        code: String,
        tests: Vec<HeldTest>,
        children: Vec<(String, String)>,
    ) -> Self {
        let passed = tests.iter().all(|test| test.outcome == "pass")
            && children.iter().all(|(_, outcome)| outcome == "pass");
        Self {
            node, level, code, tests,
            children: children.into_iter().map(|(id, _)| id).collect(),
            outcome: if passed { "pass" } else { "fail" }.into(),
        }
    }
}
