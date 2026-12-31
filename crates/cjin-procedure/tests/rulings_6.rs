// codechi:test rit
//! Rulings 47 to 51 against the stand-ins: no cap, the caller's bound, a failure outranking 5, test files run at once,
//! and results saved as each file's run finishes.
mod stand_ins;
use cjin_store::{Observations, Receipts};
use stand_ins::{id, ran, Repo};

/// The repository with `n` more test files of zone `a`, `a/test_f<i>.py`, each declared zut and holding one test.
fn with_files(n: usize) -> Repo {
    let mut repo = Repo::new();
    for i in 0..n {
        let file = format!("a/test_f{i}.py");
        for map in [&mut repo.states, &mut repo.base] {
            map.insert(file.clone(), "1".into());
        }
        repo.declared.push((file.clone(), "zut".into()));
        repo.outcomes.insert(id(&file), "pass".into());
    }
    repo
}

#[test]
fn r47_every_selected_test_runs_to_the_end() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/test_many.py".into(), "1".into());
    }
    repo.declared.push(("a/test_many.py".into(), "zut".into()));
    for n in 0..75 {
        repo.outcomes.insert(format!("py:a/test_many.py::t{n}"), "pass".into());
    }
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert_eq!(report.ran.len(), 77, "{}", report.text());
    assert_eq!((report.remaining, report.exit), (0, 0), "{}", report.text());
}

#[test]
fn r49_a_bound_stops_before_a_launch_and_the_same_command_resumes() {
    let mut repo = with_files(4);
    repo.budget = Some(2);
    let mut answered = 0;
    for round in 0..3 {
        let (report, proved) = repo.prove("zut", Some("a"), false, true);
        proved.unwrap();
        assert_eq!(report.ran.len(), 2, "round {round}: {}", report.text());
        assert_eq!(report.answered.len(), answered, "round {round}: {}", report.text());
        answered += 2;
        let expected = if round < 2 { 5 } else { 0 };
        assert_eq!(report.exit, expected, "round {round}: {}", report.text());
        assert_eq!(report.remaining, 4 - 2 * round.min(2), "round {round}: {}", report.text());
    }
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().expect("the last round writes the receipt");
    assert_eq!(receipt.tests.len(), 6);
}

#[test]
fn r49_first_launch_runs_even_when_its_stored_duration_exceeds_the_time_left() {
    let mut repo = with_files(0);
    repo.run_ms.insert(id("a/test_one.py"), 23_000);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).contains(&id("a/test_one.py")), "{}", first.text());
    repo.edit("a/test_one.py", "2");
    repo.time_left = Some(std::time::Duration::from_secs(20));
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    assert_eq!((report.remaining, report.exit), (0, 0), "{}", report.text());
}

#[test]
fn r49_a_failure_outranks_tests_left_to_run() {
    let mut repo = with_files(2);
    for outcome in repo.outcomes.values_mut() {
        *outcome = "fail".into();
    }
    repo.budget = Some(1);
    let (report, _) = repo.prove("zut", Some("a"), false, true);
    assert!(report.remaining > 0, "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
}

#[test]
fn r50_jobs_runs_that_many_test_files_at_once() {
    for jobs in [1, 2] {
        let mut repo = with_files(4);
        repo.jobs = jobs;
        let (report, proved) = repo.prove("zut", Some("a"), false, true);
        proved.unwrap();
        assert_eq!(report.ran.len(), 6, "{}", report.text());
        assert_eq!(report.exit, 0, "{}", report.text());
        assert_eq!(repo.peak.load(std::sync::atomic::Ordering::SeqCst), jobs, "--jobs {jobs}");
    }
}

#[test]
fn r51_a_killed_run_keeps_the_results_of_the_files_it_finished() {
    let mut repo = with_files(2);
    repo.kill = Some(id("a/test_three.py"));
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| repo.prove("zut", Some("a"), false, true)));
    assert!(killed.is_err(), "the run was not killed");
    for file in ["a/test_f0.py", "a/test_f1.py", "a/test_one.py"] {
        assert!(!repo.store.observations_of(&[id(file)]).unwrap().is_empty(), "{file}'s finished run was not saved");
    }
    repo.kill = None;
    let (report, _) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(ran(&report), [id("a/test_three.py")], "{}", report.text());
    assert_eq!(report.answered.len(), 3, "{}", report.text());
}

#[test]
fn r48_the_size_is_said_before_anything_runs_and_plan_says_what_it_cannot_count() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    let size = plan.size.clone().unwrap_or_default();
    assert!(size.starts_with("size: how many tests this proof would run is not yet known") && size.contains("a/test_one.py"), "{size}");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    let said = repo.said.lock().unwrap().clone();
    assert_eq!(said, ["size: this proof runs 1 test, how long they take is not yet known: none has a stored duration; the changed \
        files that selected the most: a/src.py (1)."], "{}", report.text());
    repo.edit("a/src.py", "3");
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    let size = plan.size.unwrap_or_default();
    assert!(size.starts_with("size: this proof would run 1 test, about 1 s by their stored durations;"), "{size}");
    assert!(size.ends_with("the changed files that selected the most: a/src.py (1)."), "{size}");
}
