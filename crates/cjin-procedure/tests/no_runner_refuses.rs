// codechi:test zit
mod stand_ins;
use stand_ins::{id, ran, Repo};

#[test]
fn slower_path_ting_beside_no_runner_fault() {
    let mut repo = Repo::new();
    repo.roots.retain(|root| root != "b");
    repo.edit("b/lib.rs", "2");
    repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Missing)));
    let clock = std::sync::atomic::AtomicU64::new(19);
    let (report, result) = repo.with_world(|world| {
        let ask = cjin_procedure::Ask { level: "zut".into(), base: "HEAD".into(), commit: "HEAD".into(), jobs: 1, ..Default::default() };
        let mut report = cjin_report::Report::default();
        let (_, result) = cjin_procedure::prove_on_clock(world, &repo.store, None, &ask, &mut report,
            &|| std::time::Duration::from_secs(clock.load(std::sync::atomic::Ordering::SeqCst)));
        (report, result)
    });
    result.unwrap();
    assert_eq!(report.exit, 4);
    assert!(report.faults.iter().any(|fault| fault.reason == "no-runner"));
    assert_eq!(report.slower_paths, [cjin_report::SlowerPath {
        reason: cjin_report::SlowerReason::TingNotReady, met: std::time::Duration::from_secs(19),
    }], "no-runner alongside Ting not ready");
}

#[test]
fn no_runner_refuses() {
    type Row = (&'static str, fn(&mut Repo), Option<&'static str>, bool, i32, Option<(&'static [&'static str], &'static str)>, Option<&'static str>);
    let outside = |repo: &mut Repo| repo.edit("b/lib.rs", "2");
    let rows: &[Row] = &[
        ("cargo root", |r| r.edit("a/lib.rs", "2"), None, false, 0, None, None),
        ("no root", outside, None, false, 4, Some((&["b/lib.rs"], "zone:b")), None),
        ("two uncovered files", |r| {
            r.edit("b/other.rs", "2");
            r.edit("b/lib.rs", "2");
        }, None, false, 4, Some((&["b/lib.rs", "b/other.rs"], "zone:b")), None),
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
        }, None, false, 4, Some((&["c/lib.rs"], "zone:c")), None),
        ("stored build", |r| {
            r.compiled.insert(id("a/test_one.py"), vec!["c/lib.rs".into()]);
            store_result(r, "stored build");
        }, None, false, 0, None, None),
        ("reach outside roots", |r| {
            r.edit("c/lib.rs", "2");
            r.declared.push(("c/test_c.py".into(), "zut".into()));
            r.reaches.insert("c/lib.rs".into(), vec!["c/test_c.py".into()]);
        }, None, false, 4, Some((&["c/lib.rs"], "zone:c")), None),
        ("plan matches prove", outside, None, true, 4, Some((&["b/lib.rs"], "zone:b")), None),
        ("deleted", |r| { r.base.insert("b/lib.rs".into(), "1".into()); }, None, false, 0, None, None),
        ("unvisited zone", outside, Some("a"), false, 0, None, None),
        ("the rest of the call runs", |r| {
            r.edit("b/lib.rs", "2");
            r.edit("a/src.py", "2");
        }, None, false, 4, Some((&["b/lib.rs"], "zone:b")), Some("a/test_one.py")),
        ("a stop outranks it", |r| {
            r.edit("b/lib.rs", "2");
            r.edit("a/src.py", "2");
            r.outcomes.insert(id("a/test_one.py"), "fail".into());
        }, None, false, 1, Some((&["b/lib.rs"], "zone:b")), Some("a/test_one.py")),
    ];
    for &(name, setup, zone, compare_plan, exit, uncovered, runs) in rows {
        let mut repo = Repo::new();
        repo.zones.push(("c".into(), vec!["c".into()]));
        repo.roots.retain(|root| root != "b");
        setup(&mut repo);
        let (report, result) = repo.prove("zut", zone, false, false);
        result.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let text = report.text();
        assert_eq!(report.exit, exit, "{name}: {text}");
        assert_eq!(report.refusal, None, "{name}: {text}");
        if let Some(test) = runs {
            assert!(ran(&report).contains(&id(test)), "{name}: {text}");
        }
        match uncovered {
            Some((files, node)) => {
                assert!(report.total_unknown, "{name}");
                assert_eq!(report.faults.first().map(|f| f.reason.as_str()), Some("no-runner"), "{name}");
                assert_eq!(report.faults[0].paths, files, "{name}");
                for &file in files {
                    assert!(report.findings.iter().any(|l| l.contains(file) && l.contains("no runner lists tests for it")), "{name}: {text}");
                }
                assert!(!report.receipts.iter().any(|l| l.starts_with(node)), "{name}: {text}");
                if exit == 4 {
                    assert!(text.lines().last().unwrap_or_default().starts_with("tool fault: no-runner; slower path: "), "{name}: {text}");
                }
            }
            None => assert!(report.faults.is_empty(), "{name}: {text}"),
        }
        if compare_plan {
            let (plan, result) = repo.prove("zut", zone, true, false);
            result.unwrap_or_else(|e| panic!("{name}: {e:?}"));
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

macro_rules! reach_into_runner_rows {
    ($($test:ident: ($plan:expr, $listed:expr, $kept:expr)),+ $(,)?) => {
        $(#[test]
        fn $test() {
            let mut repo = Repo::new();
            repo.zones.push(("c".into(), vec!["c".into()]));
            repo.roots.retain(|root| root != "b");
            repo.states.insert("a/helper.py".into(), "1".into());
            repo.base.insert("a/helper.py".into(), "1".into());
            repo.edit("c/lib.rs", "2");
            repo.reaches.insert("c/lib.rs".into(), vec!["a/helper.py".into()]);
            if $listed {
                repo.outcomes.insert(id("a/helper.py"), "pass".into());
            }
            repo.materialise();
            if $kept {
                use cjin_store::History;
                let states = cjin_repo::FileStates(repo.states.clone());
                let code = states.code_hash(&["a".into()]);
                let mut free = states;
                free.0.insert("a/helper.py".into(), cjin_rows::declaration_free_hash(b"1"));
                let roles = cjin_cases::FileRoles([("a/helper.py".into(), cjin_cases::FileRole::TestFile)].into());
                let note = format!("py:a\t{code}\t\t{}\t{}", roles.note_field(), free.code_hash(&["a".into()]));
                repo.store.save_feedback(cjin_store::LISTING_NOTE_KIND, &["py:a".into()], &note).unwrap();
            }
            let (report, result) = repo.prove("zut", None, $plan, false);
            result.unwrap_or_else(|e| panic!("{e:?} {}", report.text()));
            let fault = report.faults.iter().find(|fault| fault.reason == "no-runner");
            if $plan || $listed || $kept {
                assert!(fault.is_none(), "{}", report.text());
            } else {
                assert_eq!(report.exit, 4, "{}", report.text());
                assert_eq!(fault.map(|fault| fault.paths.as_slice()), Some(["c/lib.rs".to_string()].as_slice()));
            }
        })+
    };
}

reach_into_runner_rows! {
    reach_without_listed_test: (false, false, false),
    plan_reach_without_listed_test: (true, false, false),
    reach_with_listed_test: (false, true, false),
    reach_with_kept_listing: (false, false, true),
    plan_reach_with_kept_listing: (true, false, true),
}

fn store_result(repo: &mut Repo, name: &str) {
    repo.edit("c/lib.rs", "1");
    repo.base.insert("c/lib.rs".into(), "1".into());
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    assert_eq!(report.exit, 0, "{name}: {}", report.text());
    repo.edit("c/lib.rs", "2");
}
