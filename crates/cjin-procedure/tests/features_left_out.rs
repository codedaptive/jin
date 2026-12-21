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
    assert!(lines[0].starts_with("1 test target was left out: kit::seams."), "{}", report.text());
    for token in ["required-features", "may be", "a/feat/test_x.py", "a/feat/test_y.py"] {
        assert!(lines[0].contains(token), "{}", report.text());
    }
    for file in ["a/feat/test_x.py", "a/feat/test_y.py"] {
        assert!(!report.findings.iter().any(|line| line.contains(&format!("{file} declares level"))), "{}", report.text());
    }
    assert!(report.findings.iter().any(|line| line.contains("a/test_new.py declares level zut, but the runner lists no test in it")), "{}", report.text());
}

#[test]
fn a_top_level_file_is_covered_by_a_left_out_top_level_target() {
    let mut repo = Repo::new();
    repo.states.insert("test_top.py".into(), "1".into());
    repo.declared.push(("test_top.py".into(), "zut".into()));
    repo.zones.push(("root-file".into(), vec!["test_top.py".into()]));
    repo.roots.push("".into());
    repo.needs_features_folders = [("kit::seams".to_string(), "".to_string())].into();
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("test_top.py declares level zut, but the runner lists no test in it")), "{}", report.text());
    assert!(report.findings.iter().any(|line| line.starts_with("1 test target was left out: kit::seams.")
        && line.contains("test_top.py may be in one of them")), "{}", report.text());
}

#[test]
fn every_left_out_target_is_named_once_and_a_top_level_target_covers_only_top_level_files() {
    for (row, targets, start) in [
        ("no declared file under it", vec![("kit::seams", "a/feat")], "1 test target was left out: kit::seams."),
        ("root file at the repo top", vec![("kit::seams", "")], "1 test target was left out: kit::seams."),
        ("two targets", vec![("kit::top", ""), ("kit::seams", "a/feat")], "2 test targets were left out: kit::seams, kit::top."),
    ] {
        let mut repo = Repo::new();
        repo.states.insert("a/test_new.py".into(), "1".into());
        repo.declared.push(("a/test_new.py".into(), "zut".into()));
        repo.needs_features_folders = targets.iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        proved.unwrap();
        assert!(report.findings.iter().any(|line| line.contains("a/test_new.py declares level zut, but the runner lists no test in it")), "{row}: {}", report.text());
        let lines: Vec<_> = report.findings.iter().filter(|line| line.contains("kit::seams")).collect();
        assert_eq!(lines.len(), 1, "{row}: {}", report.text());
        assert!(lines[0].starts_with(start), "{row}: {}", report.text());
        assert!(!lines[0].contains("may be"), "{row}: {}", report.text());
    }
}
