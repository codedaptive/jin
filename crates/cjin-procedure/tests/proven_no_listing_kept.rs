// codechi:test zit
mod stand_ins;

use stand_ins::Repo;

macro_rules! proven_listing {
    ($($name:ident: ($setup:literal, $count:literal, $exit:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            if $setup == "shared" {
                repo.default_zones.clear();
                repo.zones = vec![
                    ("one".into(), vec!["a/one".into()]),
                    ("two".into(), vec!["a/two".into()]),
                ];
                repo.edit("a/one/src.py", "1");
                repo.edit("a/two/src.py", "1");
            }
            if $setup == "stale" {
                repo.default_zones.clear();
                repo.zones = vec![("one".into(), vec!["a/one".into()])];
                for file in ["a/one/src.py", "a/one/test_one.py"] {
                    repo.states.insert(file.into(), "1".into());
                    repo.base.insert(file.into(), "1".into());
                }
                let test = stand_ins::id("a/one/test_one.py");
                repo.declared.push(("a/one/test_one.py".into(), "zut".into()));
                repo.outcomes.insert(test.clone(), "pass".into());
                repo.reads.insert(test, vec!["a/one/src.py".into()]);
            }
            if $setup == "current" || $setup == "stale" {
                let zone = if $setup == "stale" { "one" } else { "a" };
                let (proof, result) = repo.prove("zut", Some(zone), false, true);
                result.unwrap();
                assert_eq!(proof.exit, 0, "{}", proof.text());
                if $setup == "stale" {
                    repo.edit("a/src.py", "2");
                }
            }
            if $setup == "fatal" {
                repo.broken.push("py:a".into());
                repo.edit("a/src.py", "2");
                let (proof, result) = repo.prove("zut", Some("a"), false, true);
                assert!(stand_ins::failed(result).contains("a does not compile"), "{}", proof.text());
            }
            let zone = match $setup { "shared" => None, "stale" => Some("one"), _ => Some("a") };
            repo.listed.lock().unwrap().clear();
            let (report, result) = repo.proven("zut", zone);
            result.unwrap();
            assert!(repo.listed.lock().unwrap().is_empty(), "{}", report.text());
            let line = "the tests of py:a are not known because no listing is kept for this code.";
            assert_eq!(report.findings.iter().filter(|finding| finding.as_str() == line).count(), $count, "{}", report.text());
            assert_eq!(report.exit, $exit, "{}", report.text());
            assert!(!report.text().contains("the last listing of py:a failed"), "{}", report.text());
            assert!(!report.text().contains("a does not compile"), "{}", report.text());
            if $setup == "stale" {
                assert!(report.receipts.iter().any(|receipt| receipt.contains("zone:one") && receipt.contains("holds")), "{}", report.text());
            }
            if $setup == "fatal" || $setup == "never" {
                assert!(report.stop_line.as_deref().is_some_and(|stop| stop.contains("not proven: zone:a zut has no receipt")), "{}", report.text());
            }
        }
    )+};
}

proven_listing! {
    current_listing_answers: ("current", 0, 0),
    sub_target_listing_answers_its_root_after_an_edit_elsewhere_in_it: ("stale", 0, 0),
    fatal_listing_is_not_kept: ("fatal", 1, 1),
    root_never_listed: ("never", 1, 1),
    shared_root_is_named_once: ("shared", 1, 1),
}

macro_rules! listing_in_a_sibling_zone {
    ($($name:ident: $failed:literal),+ $(,)?) => {$(
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            repo.default_zones.clear();
            repo.zones = vec![
                ("one".into(), vec!["a/one".into()]),
                ("two".into(), vec!["a/two".into()]),
            ];
            repo.edit("a/one/src.py", "1");
            repo.edit("a/two/src.py", "1");
            if $failed {
                repo.seen_failing = vec!["py:a/one".into()];
            }
            let (proof, result) = repo.prove("zut", Some("one"), false, true);
            if $failed {
                assert!(stand_ins::failed(result).starts_with("1:a/one does not compile"), "{}", proof.text());
                assert_eq!(proof.exit, 1, "{}", proof.text());
            } else {
                result.unwrap();
                assert_eq!(proof.exit, 0, "{}", proof.text());
            }
            let (report, result) = repo.proven("zut", Some("two"));
            result.unwrap();
            let text = report.text();
            assert!(!text.contains("the last listing of py:a failed"), "{text}");
            assert!(!report.stop_line.as_deref().is_some_and(|line| line.contains("the last listing of py:a failed")), "{text}");
            assert_eq!(text.lines().filter(|line| line.contains(
                "the tests of py:a are not known because no listing is kept for this code."
            )).count(), 1, "{text}");
        }
    )+};
}

listing_in_a_sibling_zone! {
    clean_listing_in_sibling_does_not_answer_zone: false,
    failed_listing_in_sibling_does_not_stop_zone: true,
}

macro_rules! beside_a_failed_listing {
    ($($name:ident: ($roots:expr, $failed:literal, $unkept:expr)),+ $(,)?) => {$(
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.edit("a/one/src.py", "1");
            repo.edit("a/two/src.py", "1");
            repo.roots = vec!["a/one".into()];
            repo.seen_failing = vec!["py:a/one".into()];
            let (proof, _) = repo.prove("zut", Some("a"), false, true);
            assert!(proof.text().contains("a/one does not compile"), "{}", proof.text());
            repo.roots = $roots.map(String::from).to_vec();
            repo.listed.lock().unwrap().clear();
            let (report, result) = repo.proven("zut", Some("a"));
            result.unwrap();
            assert!(repo.listed.lock().unwrap().is_empty(), "{}", report.text());
            let unkept: Vec<&str> = report.findings.iter().map(String::as_str)
                .filter(|finding| finding.contains("no listing is kept for this code")).collect();
            let expected: &[&str] = &$unkept;
            assert_eq!(unkept, expected, "{}", report.text());
            assert!(report.stop_line.as_deref().is_some_and(|stop| stop.contains($failed) && stop.contains("a/one does not compile")), "{}", report.text());
            assert_eq!(report.exit, 1, "{}", report.text());
        }
    )+};
}

beside_a_failed_listing! {
    root_never_listed_beside_a_failed_one_is_named: (
        ["a/one", "a/two"], "the last listing of py:a/one failed",
        ["the tests of py:a/two are not known because no listing is kept for this code."]
    ),
    root_with_a_failed_listing_line_gets_no_unkept_line: (["a"], "the last listing of py:a failed", []),
    nested_root_failed_listing_does_not_answer_for_its_parent: (
        ["a", "a/one"], "the last listing of py:a/one failed",
        ["the tests of py:a are not known because no listing is kept for this code."]
    ),
}
