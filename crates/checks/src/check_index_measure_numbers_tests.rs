use crate::{CheckFile, CheckIndex, MeasureNumber};

const TEXT: &str = "[[check]]\nid = \"m\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { qps = { min = 900 } }\n\
    [[check]]\nid = \"t\"\nrun = \"cargo test\"\n";

#[test]
fn measure_numbers_answers_each_check_from_one_index() {
    let files = [CheckFile { path: "jin.toml".into(), text: TEXT.into() }];
    let index = CheckIndex::new(&files);
    let checked = index.checks(&|_| false);
    assert_eq!(checked.problems, Vec::new());
    let numbers: Vec<_> = checked.checks.iter().map(|check| index.measure_numbers(check)).collect();
    let qps = MeasureNumber { name: "qps".into(), min: Some(900.0), max: None };
    assert_eq!(numbers, vec![vec![qps], vec![]]);
}
