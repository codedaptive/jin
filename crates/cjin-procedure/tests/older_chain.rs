// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, OUT, WT};
use cjin_runner::Chain;
use stand_ins::{ran, Repo};

const TEST: &str = "rs:a/unit/a::one_tests::works";
const MANIFEST: &str = "a/Cargo.toml";
const OUTSIDE: &str = "/outside/older-chain-input";

#[test]
fn older_chain_results() {
    let mut failures = Vec::new();
    for (label, outcome, chain, manifest_changed, top_changed, outside_changed, holds, answered) in [
        ("no chain pass control", "pass", Chain::NoChain, false, false, false, true, true),
        ("pass missing chain", "pass", Chain::Rows(vec![Row::new(WT, MANIFEST, "1")]), false, false, false, false, false),
        ("failure missing unchanged chain", "fail", Chain::Rows(vec![Row::new(WT, MANIFEST, "1")]), false, false, false, false, false),
        ("failure missing changed chain", "fail", Chain::Rows(vec![Row::new(WT, MANIFEST, "2")]), true, false, false, false, false),
        ("failure missing changed top manifest", "fail", Chain::Rows(vec![Row::new(WT, "Cargo.toml", "2")]), false, true, false, false, false),
        ("pass unknown chain", "pass", Chain::CannotTell, false, false, false, false, false),
        ("failure missing changed outside chain", "fail", Chain::Rows(vec![Row::new(OUT, OUTSIDE, "2")]), false, false, true, false, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.inline.insert(TEST.into(), "a/one_tests.rs".into());
            repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
            for path in ["a/one_tests.rs", MANIFEST, "a/trigger.rs"] {
                repo.states.insert(path.into(), "1".into());
                repo.base.insert(path.into(), "1".into());
            }
            if top_changed {
                repo.states.insert("Cargo.toml".into(), "1".into());
                repo.base.insert("Cargo.toml".into(), "1".into());
            }
            repo.listing_rows = true;
            if outside_changed {
                repo.outside.insert(OUTSIDE.into(), "1".into());
                repo.reads.insert(stand_ins::id("a/test_one.py"), vec![OUTSIDE.into()]);
                let (baseline, result) = repo.prove("zut", Some("a"), false, true);
                result.unwrap();
                assert!(baseline.ran.iter().any(|run| run.case.id == stand_ins::id("a/test_one.py") && run.outcome == "pass"), "{label}: {}", baseline.text());
                repo.with_world(|world| {
                    let receipt = world.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
                    assert_eq!(receipt.outside.get(OUTSIDE).map(String::as_str), Some("1"), "{label}");
                });
                repo.edit("a/one_tests.rs", "2");
            }
            repo.outcomes.insert(TEST.into(), outcome.into());
            let (first, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            assert!(first.ran.iter().any(|run| run.case.id == TEST && run.outcome == outcome), "{label}: {}", first.text());

            repo.chains.insert(TEST.into(), chain);
            repo.edit("a/trigger.rs", "2");
            if manifest_changed {
                repo.edit(MANIFEST, "2");
            }
            if top_changed {
                repo.edit("Cargo.toml", "2");
            }
            if outside_changed {
                repo.outside.insert(OUTSIDE.into(), "2".into());
            }
            let (keys, stored) = repo.with_world(|world| {
                let states = world.repo.file_states(world.top).unwrap();
                let registrations = world.store.registrations_of(&[TEST.into()]).unwrap();
                if outside_changed {
                    let receipt = world.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
                    assert_eq!(receipt.outside.get(OUTSIDE).map(String::as_str), Some("1"), "{label}");
                    assert!(registrations.by_test[TEST].values().flatten().all(|row| row.kind != OUT || row.name != OUTSIDE), "{label}");
                }
                if top_changed {
                    assert!(registrations.by_test[TEST].values().flatten().all(|row| row.kind != WT || row.name != "Cargo.toml"), "{label}");
                }
                let stored: Vec<String> = registrations.by_test[TEST].keys().cloned().collect();
                let keys = cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows, world.runners,
                    world.store, TEST).unwrap();
                (keys, stored)
            });
            assert_eq!(stored.len(), 1, "{label}: {stored:?}");
            assert_eq!(keys, if holds { stored } else { Vec::new() }, "{label}");
            let (second, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            assert_eq!(second.answered.iter().any(|(case, answer)| case.id == TEST && answer.outcome == outcome), answered, "{label}: {}", second.text());
            assert_eq!(ran(&second).contains(&TEST.to_string()), !answered, "{label}: {}", second.text());
        });
        if result.is_err() {
            failures.push(label);
        } else {
            println!("{label}: passed");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn older_chain_against_place_receipt() {
    let mut failures = Vec::new();
    for (label, manifest, recorded, holds) in [
        ("added in-zone manifest committed in base", "a/sub/Cargo.toml", false, false),
        ("top manifest committed in base", "Cargo.toml", false, false),
        ("recorded unchanged in-zone manifest", MANIFEST, true, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.inline.insert(TEST.into(), "a/one_tests.rs".into());
            repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
            for path in ["a/one_tests.rs", MANIFEST, "Cargo.toml"] {
                repo.states.insert(path.into(), "1".into());
                repo.base.insert(path.into(), "1".into());
            }
            repo.listing_rows = true;
            repo.outcomes.insert(TEST.into(), "pass".into());
            let (first, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            assert!(first.ran.iter().any(|run| run.case.id == TEST && run.outcome == "pass"), "{label}: {}", first.text());
            repo.with_world(|world| {
                let receipt = world.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
                assert_eq!(receipt.files.get(manifest).map(String::as_str), if recorded { Some("1") } else { None }, "{label}");
            });
            repo.edit("a/one_tests.rs", "2");
            if !recorded {
                repo.states.insert(manifest.into(), "2".into());
                repo.base.insert(manifest.into(), "2".into());
            }
            repo.outcomes.insert(TEST.into(), "fail".into());
            let (second, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            assert!(second.ran.iter().any(|run| run.case.id == TEST && run.outcome == "fail"), "{label}: {}", second.text());
            repo.with_world(|world| {
                assert_eq!(world.store.latest_receipt("zone:a", "zut").unwrap(), None, "{label}");
            });
            let mut files: std::collections::BTreeMap<String, String> =
                repo.states.iter().filter(|(path, _)| path.starts_with("a/")).map(|(p, s)| (p.clone(), s.clone())).collect();
            if !recorded {
                files.remove(manifest);
            }
            let place = cjin_store::Receipt::new("zone:a".into(), "zut".into(), "after-failure".into(), files,
                Default::default(), vec![], vec![]).unwrap();
            repo.save_receipt_now(&place);
            repo.chains.insert(TEST.into(), Chain::Rows(vec![Row::new(WT, manifest, if recorded { "1" } else { "2" })]));
            let (keys, failed_key) = repo.with_world(|world| {
                let states = world.repo.file_states(world.top).unwrap();
                let base = world.repo.file_states_at(world.top, "HEAD").unwrap();
                assert_eq!(states.file(manifest), base.file(manifest), "{label}");
                let receipt = world.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
                assert_eq!(receipt.files.get(manifest).map(String::as_str), if recorded { Some("1") } else { None }, "{label}");
                let registrations = world.store.registrations_of(&[TEST.into()]).unwrap();
                let (key, rows) = registrations.by_test[TEST].iter().find(|(_, rows)| {
                    rows.iter().any(|row| row.kind == WT && row.name == "a/one_tests.rs" && row.hash == "2")
                }).unwrap();
                assert!(rows.iter().all(|row| row.kind != WT || row.name != manifest), "{label}");
                let keys = cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows, world.runners,
                    world.store, TEST).unwrap();
                (keys, key.clone())
            });
            assert_eq!(keys, if holds { vec![failed_key] } else { Vec::new() }, "{label}");
            let (third, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            assert_eq!(third.answered.iter().any(|(case, answer)| case.id == TEST && answer.outcome == "fail"), holds, "{label}: {}", third.text());
            assert_eq!(ran(&third).contains(&TEST.to_string()), !holds, "{label}: {}", third.text());
        });
        if result.is_err() {
            failures.push(label);
        } else {
            println!("{label}: passed");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn holding_keys_places_lacking_chain_rows() {
    let mut failures = Vec::new();
    for (label, test, file, level, node, place_holds, folder_file_of, declared_holder, expected, file_of_error) in [
        ("declared zit", TEST, "a/one_tests.rs", "zit", "zone:a", true, false, false, false, None),
        ("unzoned root", "rs:top/unit/top::one_tests::works", "top/one_tests.rs", "rit", "repo", true, false, false, false, None),
        ("newest receipt omits test", TEST, "a/one_tests.rs", "zit", "zone:a", false, false, false, false, None),
        ("unchanged chain control", TEST, "a/one_tests.rs", "zit", "zone:a", true, false, false, true, None),
        ("folder file_of with declared test file", TEST, "a/src/one_tests.rs", "zut", "zone:a", true, true, false, true, None),
        ("folder file_of with declared holder", TEST, "a/src/one_tests.rs", "zit", "zone:a", true, true, true, true, None),
        ("folder target uses lowest declared level", TEST, "a/src/one_tests.rs", "zut", "zone:a", true, true, false, true, None),
        ("folder target without declared test", TEST, "a/one_tests.rs", "zut", "zone:a", true, true, false, false, None),
        ("unzoned cargo unit folder", "rs:top/unit/top::one_tests::works", "top/one_tests.rs", "rit", "repo", true, true, false, true, None),
        ("undeclared cargo test folder", "rs:a/test/plain::works", "a/one_tests.rs", "zut", "zone:a", true, true, false, true, None),
        ("folder target without a place", "py:top/src/plain_tests.py::works", "top/one_tests.rs", "zit", "repo", true, true, false, false, None),
        ("runner file_of error", TEST, "a/one_tests.rs", "zit", "zone:a", true, false, false, false, Some("file_of failed")),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            if node == "repo" {
                repo.cargo_roots.push("top".into());
            }
            if label == "folder target without a place" {
                repo.levels = Some(["zut", "zit"].map(String::from).to_vec());
            }
            repo.inline.insert(test.into(), if folder_file_of {
                if label == "undeclared cargo test folder" { "a/tests/" }
                else if node == "repo" { "top/src/" } else { "a/src/" }
            } else { file }.into());
            if declared_holder {
                repo.holders.insert(test.into(), file.into());
            }
            repo.declared.push((file.into(), level.into()));
            repo.states.insert(file.into(), "1".into());
            repo.base.insert(file.into(), "1".into());
            if label == "folder target uses lowest declared level" {
                repo.declared.push(("a/src/other_tests.rs".into(), "zit".into()));
                repo.states.insert("a/src/other_tests.rs".into(), "1".into());
                repo.base.insert("a/src/other_tests.rs".into(), "1".into());
            }
            if ["folder target without declared test", "folder target without a place", "unzoned cargo unit folder"].contains(&label) {
                let plain = if node == "repo" { "top/src/plain_tests.py" } else { "a/src/plain_tests.rs" };
                repo.undeclared.push(plain.into());
                repo.states.insert(plain.into(), "1".into());
                repo.base.insert(plain.into(), "1".into());
                let runner = if label == "unzoned cargo unit folder" { "rs:top" } else if node == "repo" { "py:top" } else { "rs:a" };
                cjin_store::Inventories::save_inventory_needing(&repo.store, runner, "listed", &[],
                    &[test.into()], &[], None, &[(test.into(), repo.inline[test].clone())]).unwrap();
            }
            if label == "undeclared cargo test folder" {
                repo.undeclared.push("a/tests/plain_tests.rs".into());
                repo.states.insert("a/tests/plain_tests.rs".into(), "1".into());
                repo.base.insert("a/tests/plain_tests.rs".into(), "1".into());
                cjin_store::Inventories::save_inventory_needing(&repo.store, "rs:a", "listed", &[],
                    &[test.into()], &[], None, &[(test.into(), repo.inline[test].clone())]).unwrap();
            }
            let manifest = if node == "repo" { "top/Cargo.toml" } else { MANIFEST };
            repo.states.insert(manifest.into(), "2".into());
            repo.base.insert(manifest.into(), "2".into());
            repo.chains.insert(test.into(), Chain::Rows(vec![Row::new(WT, manifest, "2")]));
            let node_files = |at: &str, state: &str| -> std::collections::BTreeMap<String, String> {
                let mut files: std::collections::BTreeMap<String, String> = repo.states.iter()
                    .filter(|(path, _)| at == "repo" || path.starts_with("a/")).map(|(p, s)| (p.clone(), s.clone())).collect();
                files.insert(manifest.into(), state.into());
                files
            };
            for (receipt_level, state) in [
                ("zut", "2"),
                (level, if expected || declared_holder || folder_file_of { "2" } else { "1" }),
            ] {
                if receipt_level == level && !place_holds {
                    let earlier = cjin_store::Receipt::new(
                        node.into(), level.into(), "earlier".into(),
                        node_files(node, "2"), Default::default(),
                        vec![], vec![],
                    ).unwrap();
                    repo.save_receipt_now(&earlier);
                }
                let receipt = cjin_store::Receipt::new(
                    node.into(), receipt_level.into(), format!("{receipt_level}-{state}"),
                    node_files(node, state), Default::default(),
                    vec![], vec![],
                ).unwrap();
                repo.save_receipt_now(&receipt);
            }
            if ["undeclared cargo test folder", "folder target without declared test"].contains(&label) {
                let state = if label == "undeclared cargo test folder" { "2" } else { "1" };
                let receipt = cjin_store::Receipt::new(
                    "repo".into(), "rit".into(), format!("rit-{state}"),
                    node_files("repo", state), Default::default(),
                    vec![], vec![],
                ).unwrap();
                repo.save_receipt_now(&receipt);
            }
            if label == "folder target uses lowest declared level" {
                let receipt = cjin_store::Receipt::new(
                    node.into(), "zit".into(), "zit-changed".into(),
                    node_files(node, "1"), Default::default(),
                    vec![], vec![],
                ).unwrap();
                repo.save_receipt_now(&receipt);
            }
            let rows = [Row::new(WT, file, "1")];
            let key = format!("{}seeded-failure", cjin_store::CARGO_EVIDENCE);
            cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
                test, key: &key, rows: &rows, duration_ms: Some(1), platform: "",
                outcome: "fail", output: "", caller: "", group: None, reason: None,
            }], &[]).unwrap();
            repo.file_of_error = file_of_error.map(|text| cjin_runner::RunFault::Failed(text.to_owned()));
            let keys = repo.with_world(|world| {
                let states = world.repo.file_states(world.top).unwrap();
                if folder_file_of {
                    let receipt = world.store.latest_receipt(node, level).unwrap().unwrap();
                    assert_eq!(receipt.files.get(manifest).map(String::as_str), Some("2"), "{label}");
                    assert_eq!(states.file(manifest), "2", "{label}");
                    let registrations = world.store.registrations_of(&[test.into()]).unwrap();
                    assert!(registrations.by_test[test][&key].iter().all(|row| row.kind != WT || row.name != manifest), "{label}");
                }
                if ["undeclared cargo test folder", "folder target without declared test"].contains(&label) {
                    let receipt = world.store.latest_receipt("repo", "rit").unwrap().unwrap();
                    let state = if label == "undeclared cargo test folder" { "2" } else { "1" };
                    assert_eq!(receipt.files.get(manifest).map(String::as_str), Some(state), "{label}");
                }
                if label == "folder target uses lowest declared level" {
                    let receipt = world.store.latest_receipt(node, "zit").unwrap().unwrap();
                    assert_eq!(receipt.files.get(manifest).map(String::as_str), Some("1"), "{label}");
                }
                let ready_before = repo.ready_calls.load(std::sync::atomic::Ordering::Relaxed);
                let later_before = repo.later_calls.load(std::sync::atomic::Ordering::Relaxed);
                let holder_before = repo.holder_calls.load(std::sync::atomic::Ordering::Relaxed);
                let keys = cjin_procedure::holding_keys(world.config, world.top, world.repo, &states,
                    world.rows, world.runners, world.store, test);
                if folder_file_of {
                    assert_eq!(repo.ready_calls.load(std::sync::atomic::Ordering::Relaxed), ready_before, "{label}");
                    assert_eq!(repo.later_calls.load(std::sync::atomic::Ordering::Relaxed), later_before, "{label}");
                    assert_eq!(repo.holder_calls.load(std::sync::atomic::Ordering::Relaxed), holder_before, "{label}");
                }
                keys
            });
            if let Some(error) = file_of_error {
                assert!(matches!(&keys, Err(cjin_runner::RunFault::Failed(message)) if message.contains(error)), "{label}: {keys:?}");
            } else {
                assert_eq!(keys.unwrap(), if expected { vec![key] } else { Vec::new() }, "{label}");
            }
        });
        if result.is_err() {
            failures.push(label);
        } else {
            println!("{label}: passed");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn holding_keys_rejects_a_changed_root_manifest_recorded_as_a_read() {
    let file = "a/one_tests.rs";
    let manifest = "Cargo.toml";
    let key = format!("{}seeded-pass", cjin_store::CARGO_EVIDENCE);
    let mut repo = Repo::new();
    repo.inline.insert(TEST.into(), file.into());
    repo.declared.push((file.into(), "zut".into()));
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.states.insert(manifest.into(), "2".into());
    repo.base.insert(manifest.into(), "1".into());
    repo.chains.insert(TEST.into(), Chain::Rows(vec![Row::new(WT, manifest, "2")]));
    let rows = [Row::new(WT, file, "1"), Row::new(WT, manifest, "1")];
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: TEST, key: &key, rows: &rows, duration_ms: Some(1), platform: "",
        outcome: "pass", output: "", caller: "", group: None, reason: None,
    }], &[]).unwrap();
    let files = repo.states.iter().filter(|(path, _)| path.starts_with("a/"))
        .map(|(path, state)| (path.clone(), state.clone())).collect();
    let receipt = cjin_store::Receipt::new("zone:a".into(), "zut".into(), "place".into(), files,
        Default::default(), vec![], vec![]).unwrap();
    repo.save_receipt_now(&receipt);
    let keys = repo.with_world(|world| {
        let states = world.repo.file_states(world.top).unwrap();
        cjin_procedure::holding_keys(world.config, world.top, world.repo, &states,
            world.rows, world.runners, world.store, TEST).unwrap()
    });
    assert!(keys.is_empty(), "holding keys: {keys:?}");
}

#[test]
fn unlisted_level_holds_unchanged_plain_failure() {
    let file = "a/one_tests.rs";
    let key = format!("{}unlisted-failure", cjin_store::CARGO_EVIDENCE);
    let mut repo = Repo::new();
    repo.inline.insert(TEST.into(), file.into());
    repo.declared.push((file.into(), "unknown".into()));
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.chains.insert(TEST.into(), Chain::NoChain);
    let rows = [Row::new(WT, file, "1")];
    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
        test: TEST, key: &key, rows: &rows, duration_ms: Some(1), platform: "",
        outcome: "fail", output: "", caller: "", group: None, reason: None,
    }], &[]).unwrap();
    repo.with_world(|world| {
        let states = world.repo.file_states(world.top).unwrap();
        let holding = cjin_procedure::holding_keys(world.config, world.top, world.repo, &states,
            world.rows, world.runners, world.store, TEST).unwrap();
        assert_eq!(holding, vec![key]);
    });
}

#[test]
fn placeless_holding_and_clearable_keys() {
    let mut failures = Vec::new();
    for (label, outcomes, clearable, chained, unknown_runner) in [
        ("error", &["error"][..], true, false, false),
        ("dispute", &["pass", "fail"][..], true, false, false),
        ("plain failure", &["fail"][..], false, false, false),
        ("nothing stored", &[][..], false, false, false),
        ("chained pass", &["pass"][..], false, true, false),
        ("unknown runner pass", &["pass"][..], false, false, true),
        ("unknown runner failure", &["fail"][..], false, false, true),
        ("unknown runner error", &["error"][..], true, false, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let test = if unknown_runner { "zz:a/x.py::t" } else { "py:top/src/plain_tests.py::works" };
            let file = if unknown_runner { "a/x.py" } else { "top/src/plain_tests.py" };
            let key = "placeless-result";
            let mut repo = Repo::new();
            repo.levels = Some(["zut", "zit"].map(String::from).to_vec());
            if unknown_runner {
                repo.inline.insert(test.into(), file.into());
                repo.declared.push((file.into(), "zut".into()));
            } else {
                repo.inline.insert(test.into(), "top/src/".into());
                repo.undeclared.push(file.into());
                cjin_store::Inventories::save_inventory_needing(&repo.store, "py:top", "listed", &[],
                    &[test.into()], &[], None, &[(test.into(), repo.inline[test].clone())]).unwrap();
            }
            repo.states.insert(file.into(), "1".into());
            repo.base.insert(file.into(), "1".into());
            let rows = [Row::new(WT, file, "1")];
            repo.chains.insert(test.into(), if chained { Chain::Rows(rows.to_vec()) } else { Chain::NoChain });
            for outcome in outcomes {
                cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
                    test, key, rows: &rows, duration_ms: Some(1), platform: "",
                    outcome, output: "", caller: "", group: None, reason: None,
                }], &[]).unwrap();
            }
            repo.with_world(|world| {
                let states = world.repo.file_states(world.top).unwrap();
                let observations = world.store.observations_of(&[test.into()]).unwrap();
                let holding = cjin_procedure::holding_keys(world.config, world.top, world.repo, &states,
                    world.rows, world.runners, world.store, test).unwrap();
                let registrations = world.store.registrations_of(&[test.into()]).unwrap();
                let keys = cjin_procedure::clearable_keys(test, &observations, registrations.unreadable_inputs.get(test),
                    &|id| world.store.output_for(id)).unwrap();
                assert!(holding.is_empty(), "{label}: {holding:?}");
                assert_eq!(keys, if clearable { vec![key.to_string()] } else { Vec::new() }, "{label}");
            });
        });
        if result.is_err() {
            failures.push(label);
        } else {
            println!("{label}: passed");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn older_chain_without_receipt() {
    let mut failures = Vec::new();
    for (label, chain, holds) in [
        ("failure without chain control", Chain::NoChain, true),
        ("failure missing unrecorded outside chain", Chain::Rows(vec![Row::new(OUT, OUTSIDE, "2")]), false),
        ("failure missing unrecorded worktree chain", Chain::Rows(vec![Row::new(WT, MANIFEST, "1")]), false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.inline.insert(TEST.into(), "a/one_tests.rs".into());
            repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
            repo.states.insert("a/one_tests.rs".into(), "1".into());
            repo.base.insert("a/one_tests.rs".into(), "1".into());
            repo.states.insert(MANIFEST.into(), "1".into());
            repo.base.insert(MANIFEST.into(), "1".into());
            repo.listing_rows = true;
            repo.outcomes.insert(TEST.into(), "fail".into());
            repo.chains.insert(TEST.into(), chain);
            cjin_store::Inventories::save_inventory_needing(&repo.store, "rs:a", "listed", &[],
                &[TEST.into()], &[], None, &[(TEST.into(), repo.inline[TEST].clone())]).unwrap();
            let rows = [Row::new(WT, "a/one_tests.rs", "1")];
            let key = format!("{}seeded-failure", cjin_store::CARGO_EVIDENCE);
            cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
                test: TEST, key: &key, rows: &rows, duration_ms: Some(1), platform: "",
                outcome: "fail", output: "", caller: "", group: None, reason: None,
            }], &[]).unwrap();
            let keys = repo.with_world(|world| {
                assert!(world.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{label}");
                let states = world.repo.file_states(world.top).unwrap();
                let base = world.repo.file_states_at(world.top, "HEAD").unwrap();
                assert!(!base.0.contains_key(OUTSIDE), "{label}");
                let registrations = world.store.registrations_of(&[TEST.into()]).unwrap();
                assert_eq!(&registrations.by_test[TEST][&key][..], &rows, "{label}");
                cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows, world.runners,
                    world.store, TEST).unwrap()
            });
            assert_eq!(keys, if holds { vec![key] } else { Vec::new() }, "{label}");
            let (report, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            assert_eq!(report.answered.iter().any(|(case, answer)| case.id == TEST && answer.outcome == "fail"), holds, "{label}: {}", report.text());
            assert_eq!(ran(&report).contains(&TEST.to_string()), !holds, "{label}: {}", report.text());
        });
        if result.is_err() {
            failures.push(label);
        } else {
            println!("{label}: passed");
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
