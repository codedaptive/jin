// codechi:test rit
mod stand_ins;
use cjin_ting::{NotReady, NotYetWhy::*, Note, TingError::*};
use stand_ins::{ran, Question::*, Repo};

#[test]
fn proven_never_asks_ting() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.prove("zut", None, false, false).1.unwrap();
    repo.ting_forbidden = true;
    for level in ["zut", "rit"] {
        repo.proven(level, None).1.unwrap();
    }
}

#[test]
fn only_the_bound_starts_a_wide_proof_on_stop() {
    let bound = "ccting status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let signal = "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";
    let base = "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work";
    for (question, error, wide) in [
        (Fresh, NotReady(NotReady::Failed(bound.into())), Some(format!("Ting failed: {bound}"))),
        (Fresh, NotReady(NotReady::Failed(signal.into())), None),
        (Reach("a/src.py"), Other("ccting reach was ended because Jin was told to stop, ...".into()), None),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.default_base = Some(cjin_procedure::DefaultBase::Head);
        repo.budget = wide.as_ref().map(|_| 0);
        repo.ting_fails = Some((question, error));
        let (report, result) = repo.prove("zut", None, false, false);
        assert_eq!(result.unwrap().launched, 0);
        assert_eq!(report.exit, 5, "{}", report.text());
        assert!(report.ran.is_empty());
        assert_eq!(report.wide, wide);
        assert_eq!(report.default_base.as_deref(), Some(base));
        assert!(report.text().lines().any(|line| line == base));
    }
}

#[test]
fn not_ready_selects_the_whole_touched_zone() {
    let pending = |why| Some((Fresh, NotReady(NotReady::NotYet(why))));
    let mut failures = Vec::new();
    for (failure, expected) in [
        (pending(Building), "Ting is still building its index"),
        (pending(Queued(3)), "Ting has the index queued at place 3"),
        (pending(Silent), "Ting did not answer"),
        (Some((Fresh, NotReady(NotReady::Failed("ccting status failed: invalid JSON".into())))), "Ting failed: ccting status failed: invalid JSON"),
        (Some((Files, Other("invalid file list".into()))), "invalid file list"),
        (Some((Reach("a/src.py"), NotReady(NotReady::Silent(60)))), "Ting did not answer within 60 s"),
        (Some((Fresh, NotReady(NotReady::Incomplete("3 files unparsed".into())))), "Ting's index is incomplete: 3 files unparsed"),
        (Some((Files, NotReady(NotReady::CutShort("grep limit".into())))), "Ting cut its answer short: grep limit"),
        (Some((Reach("a/src.py"), NotReady(NotReady::Incomplete("partial".into())))), "Ting's index is incomplete: partial"),
        (None, "Ting cut its answer short: every try saw a write"),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.ting_fails = failure;
        if repo.ting_fails.is_none() {
            repo.notes.push(Note { kind: "cut-short".into(), detail: "every try saw a write".into() });
        }
        let (report, result) = repo.prove("zut", None, false, false);
        let token = format!("full set, Ting not used: {expected}");
        let text = report.text();
        let size = report.size.as_deref().unwrap_or_default();
        if result.is_err() || report.exit != 0 || report.wide.as_deref() != Some(expected)
            || ran(&report) != ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]
            || !size.contains(&token) || size.contains("a/src.py") || !text.lines().last().unwrap_or_default().contains(&token)
            || text.contains("ccting sync") || text.contains("public interface") {
            failures.push(format!("{expected}: {result:?} {text}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn later_failure_replaces_all_picks_in_proof_and_plan() {
    for plan in [false, true] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        repo.ting_fails = Some((Reach("b/src.py"), Other("bad reach".into())));
        let (report, result) = repo.prove("zut", None, plan, false);
        result.unwrap();
        assert_eq!(report.exit, 0, "{}", report.text());
        let token = "full set, Ting not used: bad reach";
        assert!(report.size.as_ref().unwrap().contains(token));
        assert!(report.text().lines().last().unwrap().contains(token));
        if plan {
            assert!(report.ran.is_empty());
            assert_eq!(report.planned, ["zone:a zut: every test (full set, Ting not used: bad reach)",
                "zone:b zut: every test (full set, Ting not used: bad reach)"]);
        } else {
            assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three", "py:b/test_b.py::test_b"]);
        }
    }
}

#[test]
fn wide_zut_skips_untouched_zone_declarations() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]);
    assert!(!repo.requested_blobs.lock().unwrap().contains(&repo.states["b/test_b.py"]));
}

#[test]
fn wide_results_hold_on_the_zone_hash() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, NotReady(NotReady::Missing)));
    let (first, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert_eq!(first.ran.len(), 2);
    for test in first.ran {
        assert!(test.rows.iter().any(|row| row.kind == cjin_rows::NODE && row.name == "zone:a"));
    }
    let (second, result) = repo.prove("zut", None, false, false);
    result.unwrap();
    assert!(second.ran.is_empty(), "{}", second.text());
    assert_eq!(second.held + second.answered.len(), 2);
}

#[test]
fn repository_test_covers_even_the_untouched_zone() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Passage, Other("unknown route".into())));
    let (report, result) = repo.prove("rit", None, false, false);
    result.unwrap();
    assert_eq!(report.wide.as_deref(), Some("unknown route"));
    assert!(ran(&report).contains(&"py:a/test_three.py::test_three".into()));
    let top = report.ran.iter().find(|test| test.case.id == "py:top/test_all.py::test_all").unwrap();
    let zones: Vec<_> = top.rows.iter().filter(|r| r.kind == cjin_rows::NODE).map(|r| r.name.as_str()).collect();
    assert_eq!(zones, ["zone:a", "zone:b"]);
    assert!(!report.text().contains("through its interface"));
}
