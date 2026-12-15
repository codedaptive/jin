// codechi:test rit
//! Plan the smallest changes crossing one and two batch boundaries.

use super::*;
use std::collections::BTreeSet;

fn add_batch(repo: &Repo, lang: Language, name: &str, size: usize) {
    match lang {
        Rust => {
            let cases: String = (0..size)
                .map(|i| format!("#[test] fn test_{name}_{i}() {{}}\n"))
                .collect();
            repo.write(&format!("suite/tests/{name}.rs"), &cases);
        }
        Python => repo.write(
            &format!("suite/test_{name}.py"),
            &format!("import pytest\n@pytest.mark.parametrize('i',range({size}))\ndef test_{name}(i): assert i >= 0\n"),
        ),
    }
    repo.git(&["add", "suite"]);
}

/// Start from a recorded test and add either one target or two independently committed targets.
pub(super) fn change(lang: Language, merge: bool) -> Repo {
    let repo = lang.sample();
    repo.record(1);
    if merge {
        repo.git(&["switch", "-c", "left"]);
        add_batch(&repo, lang, "left", 60);
        repo.commit();
        repo.git(&["switch", "main"]);
        add_batch(&repo, lang, "right", 61);
        repo.commit();
        repo.git(&["merge", "--no-edit", "left"]);
        repo.json(&["proven", "HEAD"], 1);
    } else {
        add_batch(&repo, lang, "extra", 61);
    }
    repo
}

/// Verify the announced size and each distinct selection before the first launch.
pub(super) fn plan(repo: &Repo, count: usize) -> BTreeSet<String> {
    let out = repo.text(&["prove", "--plan"], 0);
    let ids: BTreeSet<_> = out.lines().filter_map(|l| l.strip_prefix("would run "))
        .map(|s| s.split_whitespace().next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), count, "{out}");
    assert!(out.contains(&format!("This change needs {count} tests, about")), "{out}");
    assert!(out.contains(&format!("in {} batches", count.div_ceil(60))), "{out}");
    assert!(out.contains(&format!("0 ran, {count} remaining")), "{out}");
    ids
}

#[cfg(test)]
both!(sixty_one_tests_need_two_batches, |lang| {
    let repo = change(lang, false);
    let before = plan(&repo, 61);
    lang.value(&repo, 2);
    let after = plan(&repo, 62);
    assert_eq!(after.difference(&before).collect::<Vec<_>>(), [&lang.id("one")]);
});

#[cfg(test)]
both!(merged_tip_needs_three_batches, |lang| {
    let repo = change(lang, true);
    plan(&repo, 121);
    repo.json(&["proven", "HEAD"], 1);
});
