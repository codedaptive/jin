// codechi:test zut
mod stand_ins;
use stand_ins::{ran, Repo};

fn check(repo: &Repo, old: &str, replacement: Option<&str>) {
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{old}: {e} {text}"));
    assert_eq!(report.exit, 0, "{old}: {text}");
    assert!(report.refusal.is_none() && !text.contains("--full"), "{old}: {text}");
    let finding = report.findings.iter().find(|line| line.starts_with(old) && line.contains("dropped"))
        .unwrap_or_else(|| panic!("{old}: {text}"));
    assert!(finding.contains(replacement.unwrap_or("nothing runs in its place")), "{finding}");
    assert_eq!(ran(&report), replacement.into_iter().collect::<Vec<_>>(), "{old}: {text}");
}

#[test]
fn regenerated_parameter_or_sibling_only_test() {
    for (old, replacement) in [
        ("py:a/test_three.py::test_three[1]", Some("py:a/test_three.py::test_three[2]")),
        ("py:a/test_three.py::test_sibling", None),
    ] {
        let mut repo = Repo::new();
        repo.states.insert("a/data.json".into(), "1".into());
        repo.base = repo.states.clone();
        repo.outcomes.insert(old.into(), "pass".into());
        repo.reads.insert(old.into(), vec!["a/data.json".into()]);
        let (first, proved) = repo.prove("zut", Some("a"), false, true);
        proved.unwrap();
        assert!(ran(&first).iter().any(|test| test == old), "{}", first.text());
        repo.outcomes.remove(old);
        if let Some(new) = replacement {
            repo.outcomes.insert(new.into(), "pass".into());
        }
        repo.edit("a/data.json", "2");
        check(&repo, old, replacement);
    }
}

#[test]
fn sibling_module_or_renamed_swift_test_in_unchanged_target() {
    let target = "a/Tests/ShopTests/";
    let file = "a/Tests/ShopTests/CartTests.swift";
    for (old, new, location) in [
        ("sw:a/Tests/ShopTests/::Sibling.CartTests/testOther", "sw:a/Tests/ShopTests/::ShopTests.CartTests/testCart", file),
        ("sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal", "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal2", target),
    ] {
        let mut repo = Repo::new();
        repo.swift_roots = vec!["a".into()];
        repo.states.insert(file.into(), "1".into());
        repo.states.insert("a/Sources/Cart.swift".into(), "1".into());
        repo.base = repo.states.clone();
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(old.into(), "pass".into());
        repo.inline.insert(old.into(), target.into());
        repo.compiled.insert(old.into(), vec!["a/Sources/Cart.swift".into()]);
        let (first, proved) = repo.prove("zut", Some("a"), false, true);
        proved.unwrap();
        assert!(ran(&first).iter().any(|test| test == old), "{}", first.text());
        repo.outcomes.remove(old);
        repo.outcomes.insert(new.into(), "pass".into());
        repo.inline.insert(new.into(), location.into());
        repo.edit("a/Sources/Cart.swift", "2");
        check(&repo, old, Some(new));
    }
}

#[test]
fn unlisted_stored_failure_still_blocks_proof() {
    let mut repo = Repo::new();
    let old = "py:a/test_three.py::test_missing";
    repo.outcomes.insert(old.into(), "fail".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert_eq!(first.exit, 1, "{}", first.text());
    repo.outcomes.remove(old);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    let text = report.text();
    assert_eq!(report.exit, 1, "{text}");
    assert!(report.refusal.is_none() && !text.contains("--full"), "{text}");
    assert!(text.contains(old) && text.contains("fail"), "{text}");
    assert!(report.answered.iter().any(|(case, answer)| case.id == old && answer.outcome == "fail"), "{text}");
    assert!(!ran(&report).iter().any(|test| test == old), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains(old) && line.contains("dropped")), "{text}");
}
