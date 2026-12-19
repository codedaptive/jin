// codechi:test zut
mod stand_ins;
use stand_ins::{id, Repo};

#[test]
fn no_runner_is_a_tool_fault() {
    type Row = (&'static str, fn(&mut Repo), Option<&'static str>, bool, i32, Option<&'static str>);
    let outside = |repo: &mut Repo| repo.edit("b/lib.rs", "2");
    let rows: &[Row] = &[
        ("cargo root", |r| r.edit("a/lib.rs", "2"), None, false, 0, None),
        ("no root", outside, None, false, 4, Some("b/lib.rs")),
        ("pytest outside roots", |r| r.edit("c/util.py", "2"), None, false, 0, None),
        ("document", |r| r.edit("b/notes.md", "2"), None, false, 0, None),
        ("uncertain reach into root", |r| {
            r.edit("c/lib.rs", "2");
            r.reaches.insert("c/lib.rs".into(), vec!["a/test_one.py".into()]);
            r.uncertain.push("a/test_one.py".into());
        }, None, false, 0, None),
        ("stored read", |r| {
            r.reads.insert(id("a/test_one.py"), vec!["c/lib.rs".into()]);
            store_result(r, "stored read");
        }, None, false, 0, None),
        ("dropped-root stored reader", |r| {
            r.reads.insert(id("a/test_one.py"), vec!["c/lib.rs".into()]);
            store_result(r, "dropped-root stored reader");
            r.roots.retain(|root| root != "a");
        }, None, false, 4, Some("c/lib.rs")),
        ("stored build", |r| {
            r.compiled.insert(id("a/test_one.py"), vec!["c/lib.rs".into()]);
            store_result(r, "stored build");
        }, None, false, 0, None),
        ("reach outside roots", |r| {
            r.edit("c/lib.rs", "2");
            r.declared.push(("c/test_c.py".into(), "zut".into()));
            r.reaches.insert("c/lib.rs".into(), vec!["c/test_c.py".into()]);
        }, None, false, 4, Some("c/lib.rs")),
        ("plan matches prove", outside, None, true, 4, Some("b/lib.rs")),
        ("deleted", |r| { r.base.insert("b/lib.rs".into(), "1".into()); }, None, false, 0, None),
        ("unvisited zone", outside, Some("a"), false, 0, None),
    ];
    for &(name, setup, zone, compare_plan, exit, uncovered) in rows {
        let mut repo = Repo::new();
        repo.zones.push(("c".into(), vec!["c".into()]));
        repo.roots.retain(|root| root != "b");
        setup(&mut repo);
        let (report, result) = repo.prove("zut", zone, false, false);
        result.unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(report.exit, exit, "{name}: {}", report.text());
        assert_eq!(report.refusal, None, "{name}");
        let text = report.text();
        if let Some(file) = uncovered {
            assert!(report.total_unknown, "{name}");
            assert!(text.contains(&format!("{file}: no runner lists tests for it")), "{name}: {text}");
            let last = text.lines().last().unwrap();
            assert!(last.starts_with("tool fault: no-runner; slower path: "), "{name}: {text}");
            assert!(last.contains("roots") && last.contains("jin.toml"), "{name}: {last}");
        }
        if compare_plan {
            let (plan, result) = repo.prove("zut", zone, true, false);
            result.unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(plan.plan, "{name}");
            assert!(plan.total_unknown, "{name}");
            assert_eq!(plan.exit, 4, "{name}");
            assert_eq!(plan.text().lines().last(), text.lines().last(), "{name}");
        }
    }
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
