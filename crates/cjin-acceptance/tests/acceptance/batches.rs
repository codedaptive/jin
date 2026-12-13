//! A change adds independent tests after a small initial recording.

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
            &format!(
                "import pytest\n@pytest.mark.parametrize('i',range({size}))\ndef test_{name}(i): assert i >= 0\n"
            ),
        ),
    }
    repo.git(&["add", "suite"]);
}

/// Check every batch and reject duplicate runs across invocations.
fn batch(repo: &Repo, seen: &mut BTreeSet<String>, pending: usize) -> String {
    let n = pending.min(60);
    let exit = if pending > n { 5 } else { 0 };
    let out = repo.text(&["prove"], exit);
    assert!(
        out.contains(&format!("{n} ran, {} remaining. exit {exit}", pending - n)),
        "{out}"
    );
    let before = seen.len();
    for line in out.lines().filter(|l| l.starts_with("ran pass ")) {
        let id = line.split_whitespace().nth(3).unwrap();
        assert!(seen.insert(id.to_owned()), "duplicate {id}: {out}");
    }
    assert_eq!(seen.len() - before, n, "{out}");
    out
}

both!(sixty_one_tests_run_in_two_named_batches, |lang| {
    let repo = lang.sample();
    repo.record(1);
    add_batch(&repo, lang, "extra", 61);
    let mut seen = BTreeSet::new();
    let first = batch(&repo, &mut seen, 61);
    let last = batch(&repo, &mut seen, 1);
    assert!(
        first.contains("This change needs 61 tests") && first.contains("2 batches"),
        "{first}"
    );
    assert!(
        last.contains("This change needs ") && last.contains("tests, about"),
        "{last}"
    );
});

both!(an_edit_between_batches_selects_another_test, |lang| {
    let repo = lang.sample();
    repo.record(1);
    add_batch(&repo, lang, "extra", 61);
    let mut seen = BTreeSet::new();
    batch(&repo, &mut seen, 61);
    lang.value(&repo, 2);
    let last = batch(&repo, &mut seen, 2);
    assert!(last.contains(&lang.id("one")), "{last}");
});

both!(merged_tip_finishes_three_batches_before_the_gate, |lang| {
    let repo = lang.sample();
    repo.record(1);
    repo.git(&["switch", "-c", "left"]);
    add_batch(&repo, lang, "left", 60);
    repo.commit();
    repo.git(&["switch", "main"]);
    add_batch(&repo, lang, "right", 61);
    repo.commit();
    repo.git(&["merge", "--no-edit", "left"]);
    let mut seen = BTreeSet::new();
    for pending in [121, 61, 1] {
        repo.json(&["proven", "HEAD"], 1);
        batch(&repo, &mut seen, pending);
    }
    let gate = repo.text(&["proven", "HEAD"], 0);
    assert!(gate.contains("122 tests pass"), "{gate}");
});
