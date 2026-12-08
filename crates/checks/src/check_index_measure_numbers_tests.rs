use crate::{CheckFile, CheckIndex, MeasureNumber};

fn number(name: &str, min: Option<f64>, max: Option<f64>) -> MeasureNumber {
    MeasureNumber { name: name.to_string(), min, max }
}

const ROOT: &str = "[[check]]\nid = \"a\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { p50_ms = { max = 40 } }\n\
    [[check]]\nid = \"b\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { qps = { min = 900 }, rows = {} }\n\
    [[check]]\nid = \"m\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { qps = { min = 900 } }\n\
    [[check]]\nid = \"t\"\nrun = \"cargo test\"\n";

/// `d` starts at the same line and column as `a`, in another file.
const NESTED: &str = "[[check]]\nid = \"d\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { other = {} }\n";

#[test]
fn measure_numbers_answers_each_check_from_one_index() {
    let files = [
        CheckFile { path: "jin.toml".into(), text: ROOT.into() },
        CheckFile { path: "x/jin.toml".into(), text: NESTED.into() },
    ];
    let index = CheckIndex::new(&files);
    let checked = index.checks(&|_| false);
    assert_eq!(checked.problems, Vec::new());
    let cases = [
        ("a", vec![number("p50_ms", None, Some(40.0))]),
        ("b", vec![number("qps", Some(900.0), None), number("rows", None, None)]),
        ("m", vec![number("qps", Some(900.0), None)]),
        ("t", vec![]),
        ("d", vec![number("other", None, None)]),
    ];
    for (id, numbers) in cases {
        let check = checked.checks.iter().find(|check| check.id == id).unwrap();
        assert_eq!(index.measure_numbers(check), numbers, "{id}");
    }
}
