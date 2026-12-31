use cjin_cases::{TestCase, TestKind};
use cjin_runner::RunError;

pub(crate) fn selected_ids(cases: &[&TestCase], case: &TestCase, file: &str) -> Result<Vec<String>, RunError> {
    let mut ids = Vec::new();
    for c in cases {
        match &c.kind {
            TestKind::Swift { node } if c.runner == case.runner && c.file() == file => {
                ids.push(node.split_once("::").map_or(node.as_str(), |(_, id)| id).to_string());
            }
            _ => return Err(format!("{} is outside the selected swift file", c.id).into()),
        }
    }
    Ok(ids)
}
