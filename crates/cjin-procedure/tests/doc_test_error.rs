// codechi:test rit
mod stand_ins;
use stand_ins::{ran, Repo};

const TEST: &str = "rs:a/doc/a::src/governor.rs - Governor (line 13)";

fn repo_with_doc_test() -> Repo {
    let mut repo = Repo::new();
    repo.inline.insert(TEST.into(), "a/src/governor.rs".into());
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/src/governor.rs".into(), "1".into());
    }
    repo.outcomes.insert(TEST.into(), "error".into());
    repo.reasons.insert(TEST.into(), "Cargo build failed: openssl-sys build script failed".into());
    repo.compiled.insert(TEST.into(), vec!["a/src/governor.rs".into(), "b/src.py".into()]);
    repo
}

#[test]
fn stored_doc_test_error_does_not_answer_after_a_build_input_changes() {
    for (label, file, state) in [
        ("own source", "a/src/governor.rs", "3"),
        ("built from another zone", "b/src.py", "2"),
    ] {
        let mut repo = repo_with_doc_test();
        repo.edit("a/src/governor.rs", "2");
        let (first, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: first prove failed: {:?}", proved.err());
        assert!(ran(&first).contains(&TEST.to_string()), "{label}: doc test did not run: {}", first.text());
        assert!(first.ran.iter().any(|run| run.case.id == TEST && run.outcome == "error"),
            "{label}: doc test did not store an error: {}", first.text());

        repo.edit(file, state);
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: second prove failed: {:?}", proved.err());
        assert!(!report.answered.iter().any(|(case, _)| case.id == TEST),
            "{label}: answered from the stored error after a build input changed: {}", report.text());
        assert!(ran(&report).contains(&TEST.to_string()), "{label}: doc test did not run again: {}", report.text());
        println!("{label}: passed");
    }
}

#[test]
fn judge_forget_clears_a_stored_error_on_holding_and_other_code() {
    let mut repo = repo_with_doc_test();
    repo.edit("a/src/governor.rs", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "first prove failed: {:?}", proved.err());
    assert!(first.ran.iter().any(|run| run.case.id == TEST && run.outcome == "error"));

    let mut original = Vec::new();
    let mut failures = Vec::new();
    for (label, edit) in [("holding code", false), ("other code", true)] {
        if edit {
            repo.edit("b/src.py", "2");
        }
        let (mut holding, plan) = repo.with_world(|world| {
            let states = world.repo.file_states(world.top).unwrap();
            let registrations = world.store.registrations_of(&[TEST.into()]).unwrap();
            let groups = cjin_store::groups_for(world.store,
                registrations.by_test.values().flatten().flat_map(|(_, rows)| rows.iter())).unwrap();
            let observations = world.store.observations_of(&[TEST.into()]).unwrap();
            let holding = cjin_procedure::holding_keys(world.config, &states, world.rows, TEST, &registrations, &groups);
            let plan = cjin_procedure::judge_forget(TEST, &observations, &holding, &|id| world.store.output_for(id)).unwrap();
            (holding, plan)
        });
        holding.sort();
        if !edit {
            original = holding.clone();
        }
        let result = std::panic::catch_unwind(|| {
            if edit {
                assert!(holding.is_empty(), "{label}: {holding:?}");
            } else {
                assert!(!holding.is_empty(), "{label}");
            }
            assert_eq!(plan.clear, original, "{label}: clear");
            assert_eq!(plan.holding.as_ref().map(|answer| answer.outcome.as_str()),
                if edit { None } else { Some("error") }, "{label}: holding");
            println!("{label}: passed");
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn holding_keys_and_prove_agree_on_a_stored_doc_test_error() {
    for (label, reads, holds) in [
        ("read outside the zone", true, true),
        ("built from another zone", false, false),
    ] {
        let mut repo = repo_with_doc_test();
        if reads {
            repo.reads.insert(TEST.into(), vec!["b/src.py".into()]);
            repo.compiled.insert(TEST.into(), vec!["a/src/governor.rs".into()]);
        }
        repo.edit("a/src/governor.rs", "2");
        let (first, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: first prove failed: {:?}", proved.err());
        assert!(first.ran.iter().any(|run| run.case.id == TEST && run.outcome == "error"),
            "{label}: doc test did not store an error: {}", first.text());

        repo.edit("b/src.py", "2");
        let keys = repo.with_world(|world| {
            let states = world.repo.file_states(world.top).unwrap();
            let registrations = world.store.registrations_of(&[TEST.into()]).unwrap();
            let groups = cjin_store::groups_for(world.store,
                registrations.by_test.values().flatten().flat_map(|(_, rows)| rows.iter())).unwrap();
            cjin_procedure::holding_keys(world.config, &states, world.rows, TEST, &registrations, &groups)
        });
        assert_eq!(!keys.is_empty(), holds, "{label}: holding keys: {keys:?}");
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: second prove failed: {:?}", proved.err());
        assert_eq!(report.answered.iter().any(|(case, _)| case.id == TEST), holds, "{label}: {}", report.text());
        assert_eq!(ran(&report).contains(&TEST.to_string()), !holds, "{label}: {}", report.text());
    }
}
