// codechi:test zit
mod stand_ins;
use stand_ins::Repo;

#[test]
fn a_declared_file_under_an_off_by_default_target_gets_the_left_out_line_once_not_lists_no_test() {
    let mut repo = Repo::new();
    for file in ["a/feat/test_x.py", "a/feat/test_y.py", "a/test_new.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.declared.push((file.into(), "zut".into()));
    }
    repo.needs_features_folders = [("kit::seams".to_string(), "a/feat".to_string())].into();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    let lines: Vec<_> = report.findings.iter().filter(|line| line.contains("kit::seams")).collect();
    assert_eq!(lines.len(), 1, "{}", report.text());
    assert!(lines[0].starts_with("1 test targets were left out: kit::seams."), "{}", report.text());
    for token in ["required-features", "may be", "a/feat/test_x.py", "a/feat/test_y.py"] {
        assert!(lines[0].contains(token), "{}", report.text());
    }
    for file in ["a/feat/test_x.py", "a/feat/test_y.py"] {
        assert!(!report.findings.iter().any(|line| line.contains(&format!("{file} declares level"))), "{}", report.text());
    }
    assert!(report.findings.iter().any(|line| line.contains("a/test_new.py declares level zut, but the runner lists no test in it")), "{}", report.text());
}
