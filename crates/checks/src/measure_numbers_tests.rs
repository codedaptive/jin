use crate::{measure_numbers, read_checks, CheckFile, MeasureNumber};

fn file(path: &str, text: &str) -> CheckFile {
    CheckFile { path: path.to_string(), text: text.to_string() }
}

fn number(name: &str, min: Option<f64>, max: Option<f64>) -> MeasureNumber {
    MeasureNumber { name: name.to_string(), min, max }
}

const ROOT: &str = "[[check]]\nid = \"a\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { p50_ms = { max = 40 } }\n\
    [[check]]\nid = \"b\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { qps = { min = 900 }, rows = {} }\n\
    [[check]]\nid = \"c\"\nrun = \"cargo test\"\n";

/// `d` starts at the same line and column as `a`, in another file.
const NESTED: &str = "[[check]]\nid = \"d\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { other = {} }\n";

#[test]
fn measure_numbers_gives_the_numbers_of_each_check_read_checks_returned() {
    let files = [file("tensile.toml", ROOT), file("x/tensile.toml", NESTED)];
    let checked = read_checks(&files, &|_| false);
    assert_eq!(checked.problems, Vec::new());
    let cases = [
        ("a", vec![number("p50_ms", None, Some(40.0))]),
        ("b", vec![number("qps", Some(900.0), None), number("rows", None, None)]),
        ("c", vec![]),
        ("d", vec![number("other", None, None)]),
    ];
    for (id, numbers) in cases {
        let check = checked.checks.iter().find(|c| c.id == id).unwrap();
        assert_eq!(measure_numbers(&files, check), numbers, "{id}");
    }
}
