use receipts::{Outcome, Verdict};

use super::stood_still::stood_still;

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

#[test]
fn stood_still_keeps_or_breaks_the_outcome_naming_the_changed_paths() {
    let killed = "the run was killed by a signal";
    let limit = "the run passed the check's limit";
    let rows: [(&str, Outcome, &str, &[&str], Outcome); 8] = [
        ("same hash", outcome(Verdict::Failed, "", Some(1)), "a", &["x"], outcome(Verdict::Failed, "", Some(1))),
        ("same hash, hung", outcome(Verdict::Hung, limit, None), "a", &["x"], outcome(Verdict::Hung, limit, None)),
        (
            "one path, exit code kept",
            outcome(Verdict::Proven, "", Some(3)),
            "b",
            &["Cargo.lock"],
            outcome(Verdict::Broken, "covered code changed during the run: Cargo.lock", Some(3)),
        ),
        (
            "earlier reason replaced",
            outcome(Verdict::Broken, killed, None),
            "b",
            &["src/a.rs"],
            outcome(Verdict::Broken, "covered code changed during the run: src/a.rs", None),
        ),
        (
            "two paths",
            outcome(Verdict::Proven, "", Some(0)),
            "b",
            &["a", "b"],
            outcome(Verdict::Broken, "covered code changed during the run: a, b", Some(0)),
        ),
        (
            "three paths",
            outcome(Verdict::Proven, "", Some(0)),
            "b",
            &["a", "b", "c"],
            outcome(Verdict::Broken, "covered code changed during the run: a, b, c", Some(0)),
        ),
        (
            "five paths",
            outcome(Verdict::Failed, "", Some(1)),
            "b",
            &["a", "b", "c", "d", "e"],
            outcome(Verdict::Broken, "covered code changed during the run: a, b, c and 2 more", Some(1)),
        ),
        (
            "no paths",
            outcome(Verdict::Proven, "", Some(0)),
            "b",
            &[],
            outcome(Verdict::Broken, "covered code changed during the run", Some(0)),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, given, after, paths, want)| {
            let got = stood_still(given, "a", after, || paths.iter().map(|path| (*path).to_owned()).collect());
            (got != want).then(|| format!("{name}: want {want:?}, got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn stood_still_does_not_ask_for_the_paths_when_the_hashes_agree() {
    let kept = stood_still(outcome(Verdict::Proven, "", Some(0)), "a", "a", || panic!("paths asked for"));
    assert_eq!(kept, outcome(Verdict::Proven, "", Some(0)));
}
