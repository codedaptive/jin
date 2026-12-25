// codechi:test zut
use crate::bound_call_line::bound_call_line;
use cjin_report::Report;

#[test]
fn bound_call_line_names_the_work_left_unless_already_said() {
    let node = "a/test_one.py::test_cut".to_string();
    let case = cjin_cases::TestCase { id: format!("py:{node}"), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node } };
    let pending = vec![(case, vec!["the bound passed".to_string()])];
    let roots = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    let told = "Jin was told to stop; placement stopped.";
    for (label, report, unlisted, expected) in [
        ("pending work names the tests left", Report { pending: pending.clone(), ..Report::default() }, roots(&[]),
            Some("the bound passed; tests left: py:a/test_one.py::test_cut (1).")),
        ("roots only names the roots not listed", Report::default(), roots(&["py:b"]),
            Some("the bound passed; roots not listed: py:b.")),
        ("tests left plus roots names both", Report { pending: pending.clone(), ..Report::default() }, roots(&["py:b", "py:top"]),
            Some("the bound passed; tests left: py:a/test_one.py::test_cut (1); roots not listed: py:b, py:top.")),
        ("nothing pending and no root writes nothing", Report::default(), roots(&[]), None),
        ("an existing stop line is kept",
            Report { pending: pending.clone(), stop_line: Some(told.into()), ..Report::default() }, roots(&["py:b"]), Some(told)),
        ("a bound line in findings writes nothing",
            Report { findings: vec!["the bound passed; earlier.".into()], ..Report::default() }, roots(&["py:b"]), None),
        ("a bound line in the refusal writes nothing",
            Report { pending: pending.clone(), refusal: Some("the bound passed; earlier.".into()), ..Report::default() }, roots(&["py:b"]), None),
        ("a bound line after the cut wait's line in the refusal writes nothing",
            Report { pending, refusal: Some("the wait was stopped.\nthe bound passed; earlier.".into()), ..Report::default() }, roots(&["py:b"]), None),
    ] {
        let mut report = report;
        bound_call_line(&mut report, 1, &unlisted);
        assert_eq!(report.stop_line.as_deref(), expected, "{label}");
    }
}
