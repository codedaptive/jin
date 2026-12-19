// codechi:test zit
mod stand_ins;
use stand_ins::{id, ran, Repo};

#[test]
fn no_runner_refuses() {
    type Row = (&'static str, fn(&mut Repo), Option<&'static str>, bool, i32, Option<(&'static str, &'static str)>, Option<&'static str>);
    let outside = |repo: &mut Repo| repo.edit("b/lib.rs", "2");
    let rows: &[Row] = &[
        ("cargo root", |r| r.edit("a/lib.rs", "2"), None, false, 0, None, None),
        ("no root", outside, None, false, 4, Some(("b/lib.rs", "zone:b")), None),
        ("pytest outside roots", |r| r.edit("c/util.py", "2"), None, false, 0, None, None),
        ("document", |r| r.edit("b/notes.md", "2"), None, false, 0, None, None),
        ("uncertain reach into root", |r| {
            r.edit("c/lib.rs", "2");
            r.reaches.insert("c/lib.rs".into(), vec!["a/test_one.py".into()]);
            r.uncertain.push("a/test_one.py".into());
        }, None, false, 0, None, None),
        ("stored read", |r| {
            r.reads.insert(id("a/test_one.py"), vec!["c/lib.rs".into()]);
            store_result(r, "stored read");
        }, None, false, 0, None, None),
        ("dropped-root stored reader", |r| {
            r.reads.insert(id("a/test_one.py"), vec!["c/lib.rs".into()]);
            store_result(r, "dropped-root stored reader");
            r.roots.retain(|root| root != "a");
        }, None, false, 4, Some(("c/lib.rs", "zone:c")), None),
        ("stored build", |r| {
            r.compiled.insert(id("a/test_one.py"), vec!["c/lib.rs".into()]);
            store_result(r, "stored build");
        }, None, false, 0, None, None),
        ("reach outside roots", |r| {
            r.edit("c/lib.rs", "2");
            r.declared.push(("c/test_c.py".into(), "zut".into()));
            r.reaches.insert("c/lib.rs".into(), vec!["c/test_c.py".into()]);
        }, None, false, 4, Some(("c/lib.rs", "zone:c")), None),
        ("plan matches prove", outside, None, true, 4, Some(("b/lib.rs", "zone:b")), None),
        ("deleted", |r| { r.base.insert("b/lib.rs".into(), "1".into()); }, None, false, 0, None, None),
        ("unvisited zone", outside, Some("a"), false, 0, None, None),
        ("the rest of the call runs", |r| {
            r.edit("b/lib.rs", "2");
            r.edit("a/src.py", "2");
        }, None, false, 4, Some(("b/lib.rs", "zone:b")), Some("a/test_one.py")),
        ("a stop outranks it", |r| {
            r.edit("b/lib.rs", "2");
            r.edit("a/src.py", "2");
            r.outcomes.insert(id("a/test_one.py"), "fail".into());
        }, None, false, 1, Some(("b/lib.rs", "zone:b")), Some("a/test_one.py")),
    ];
    for &(name, setup, zone, compare_plan, exit, uncovered, runs) in rows {
        let mut repo = Repo::new();
        repo.zones.push(("c".into(), vec!["c".into()]));
        repo.roots.retain(|root| root != "b");
        setup(&mut repo);
        let (report, result) = repo.prove("zut", zone, false, false);
        result.unwrap_or_else(|e| panic!("{name}: {e}"));
        let text = report.text();
        assert_eq!(report.exit, exit, "{name}: {text}");
        assert_eq!(report.refusal, None, "{name}: {text}");
        if let Some(test) = runs {
            assert!(ran(&report).contains(&id(test)), "{name}: {text}");
        }
        match uncovered {
            Some((file, node)) => {
                assert!(report.total_unknown, "{name}");
                assert_eq!(report.faults.first().map(|f| f.reason.as_str()), Some("no-runner"), "{name}");
                assert!(report.findings.iter().any(|l| l.contains(file) && l.contains("no runner lists tests for it")), "{name}: {text}");
                assert!(!report.receipts.iter().any(|l| l.starts_with(node)), "{name}: {text}");
                if exit == 4 {
                    assert!(text.lines().last().unwrap_or_default().starts_with("tool fault: no-runner; slower path: "), "{name}: {text}");
                }
            }
            None => assert!(report.faults.is_empty(), "{name}: {text}"),
        }
        if compare_plan {
            let (plan, result) = repo.prove("zut", zone, true, false);
            result.unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(plan.plan, "{name}");
            assert!(plan.total_unknown, "{name}");
            assert_eq!(plan.exit, 4, "{name}");
            assert_eq!(plan.faults, report.faults, "{name}");
            let lines = |r: &cjin_report::Report| r.findings.iter().filter(|l| l.contains("no runner lists tests for it")).cloned().collect::<Vec<_>>();
            assert_eq!(lines(&plan), lines(&report), "{name}");
            assert!(!plan.planned.is_empty(), "{name}: the plan goes on: {}", plan.text());
        }
    }
}

#[test]
fn contract_wide_refuses_a_file_covered_only_by_picked_reach() {
    let mut repo = Repo::new();
    repo.roots.retain(|root| root != "b");
    repo.roots.push("b/test_b.py".into());
    repo.edit("b/lib.rs", "2");
    repo.edit("a/src.py", "2");
    repo.reaches.insert("b/lib.rs".into(), vec!["b/test_b.py".into()]);
    let (picked, result) = repo.prove("zut", None, true, false);
    result.unwrap();
    assert_eq!(picked.exit, 0, "{}", picked.text());
    repo.placement_error = Some(cjin_ting::TingError::TooOld("0.9".into()));
    let (wide, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert!(wide.wide.is_some(), "{}", wide.text());
    assert_eq!(wide.exit, 4, "{}", wide.text());
    assert!(wide.faults.iter().any(|fault| fault.reason == "no-runner"), "{}", wide.text());
    assert!(wide.findings.iter().any(|line| line.contains("b/lib.rs") && line.contains("no runner lists tests for it")), "{}", wide.text());
}

fn store_result(repo: &mut Repo, name: &str) {
    repo.edit("c/lib.rs", "1");
    repo.base.insert("c/lib.rs".into(), "1".into());
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(report.exit, 0, "{name}: {}", report.text());
    repo.edit("c/lib.rs", "2");
}
