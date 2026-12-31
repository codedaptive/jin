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
fn holding_keys_rejects_a_changed_read_at_the_repository_place() {
    let test = "py:a/test_repo.py::test_repo";
    let mut repo = Repo::new();
    repo.declared.push(("a/test_repo.py".into(), "rit".into()));
    repo.states.insert("a/test_repo.py".into(), "1".into());
    repo.base.insert("a/test_repo.py".into(), "1".into());
    repo.outcomes.insert(test.into(), "pass".into());
    repo.reads.insert(test.into(), vec!["b/src.py".into()]);
    let (first, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == "pass"), "{}", first.text());

    repo.edit("b/src.py", "2");
    let keys = repo.with_world(|world| {
        let states = world.repo.file_states(world.top).unwrap();
        cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows,
            world.runners, world.store, test).unwrap()
    });
    assert!(keys.is_empty(), "holding keys: {keys:?}");
    let (second, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    assert!(ran(&second).iter().any(|id| id == test), "{}", second.text());
}

#[test]
fn holding_keys_do_not_place_an_unzoned_product_doc_test_at_the_repository() {
    let test = "rs:top/doc/top::src/governor.rs - Governor (line 13)";
    let file = "top/src/governor.rs";
    let key = format!("{}unzoned-pass", cjin_store::CARGO_EVIDENCE);
    let mut repo = Repo::new();
    repo.cargo_roots.push("top".into());
    repo.inline.insert(test.into(), file.into());
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.texts.insert(file.into(), "plain body\n".into());
    let rows = [cjin_rows::Row::new(cjin_rows::WT, file, "1")];
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test, key: &key, rows: &rows, duration_ms: Some(1), platform: "",
        outcome: "pass", output: "", caller: "", group: None, reason: None,
    }], &[]).unwrap();

    let keys = repo.with_world(|world| {
        let registrations = world.store.registrations_of(&[test.into()]).unwrap();
        assert!(registrations.by_test[test].contains_key(&key));
        let states = world.repo.file_states(world.top).unwrap();
        cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows,
            world.runners, world.store, test).unwrap()
    });
    assert!(keys.is_empty(), "unzoned product doc test held keys: {keys:?}");
}

#[test]
fn clearable_keys_includes_a_stored_error_on_holding_and_other_code() {
    let mut repo = repo_with_doc_test();
    repo.edit("a/src/governor.rs", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "first prove failed: {:?}", proved.err());
    assert!(first.ran.iter().any(|run| run.case.id == TEST && run.outcome == "error"));

    let mut original = Vec::new();
    for (label, edit) in [("holding code", false), ("other code", true)] {
        if edit {
            repo.edit("b/src.py", "2");
        }
        let (mut holding, clearable) = repo.with_world(|world| {
            let states = world.repo.file_states(world.top).unwrap();
            let registrations = world.store.registrations_of(&[TEST.into()]).unwrap();
            let observations = world.store.observations_of(&[TEST.into()]).unwrap();
            (cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows,
                world.runners, world.store, TEST).unwrap(),
                cjin_procedure::clearable_keys(TEST, &observations, registrations.unreadable_inputs.get(TEST),
                    &|id| world.store.output_for(id)).unwrap())
        });
        holding.sort();
        if !edit {
            assert!(!holding.is_empty(), "{label}");
            original = holding.clone();
        } else {
            assert!(holding.is_empty(), "{label}: {holding:?}");
        }
        assert_eq!(clearable, original, "{label}");
        println!("{label}: passed");
    }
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
            cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows,
                world.runners, world.store, TEST).unwrap()
        });
        assert_eq!(!keys.is_empty(), holds, "{label}: holding keys: {keys:?}");
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        assert!(proved.is_ok(), "{label}: second prove failed: {:?}", proved.err());
        assert_eq!(report.answered.iter().any(|(case, _)| case.id == TEST), holds, "{label}: {}", report.text());
        assert_eq!(ran(&report).contains(&TEST.to_string()), !holds, "{label}: {}", report.text());
    }
}
