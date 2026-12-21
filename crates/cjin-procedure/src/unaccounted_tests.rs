// codechi:test zut
use crate::unaccounted::unaccounted;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Answer, Ran, Report};

fn case(id: &str) -> TestCase {
    TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } }
}

#[test]
fn unaccounted_buckets_and_presence() {
    let owed = [
        (case("a"), "a.py".into()),
        (case("b"), "b.py".into()),
        (case("c"), "c.py".into()),
        (case("d"), "d.py".into()),
        (case("e"), "e.py".into()),
        (case("f"), "f.py".into()),
        (case("g"), "g.py".into()),
    ];
    let gone = std::collections::BTreeSet::from(["g".into()]);
    let mut report = Report::default();
    report.ran.push(Ran { case: case("a"), outcome: "pass".into(), why_error: String::new(), reason: None,
        seconds: 0.0, result_id: String::new(), output: String::new(), rows: Vec::new(), reads: Vec::new(),
        compiled: Default::default(), why: Vec::new(), duration_ms: 0 });
    report.answered.push((case("b"), Answer { outcome: "pass".into(), result_id: String::new(), message: String::new() }));
    report.pending.push((case("c"), Vec::new()));
    report.left_out.push(("d".into(), "d.py".into()));
    for (row, pick, expected) in [
        ("ran", &owed[0], vec![]),
        ("answered", &owed[1], vec![]),
        ("pending", &owed[2], vec![]),
        ("left out", &owed[3], vec![]),
        ("absent", &owed[4], vec![]),
        ("present", &owed[5], vec!["f"]),
        ("gone", &owed[6], vec![]),
    ] {
        assert_eq!(unaccounted(std::slice::from_ref(pick), &report, &gone, &|file| file != "e.py"), expected, "{row}");
    }
    let repeated = [owed[5].clone(), owed[4].clone(), owed[5].clone()];
    assert_eq!(unaccounted(&repeated, &report, &gone, &|_| true), ["e", "f"]);
}
