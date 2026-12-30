// codechi:test zit
mod stand_ins;
use cjin_nodes::ROOT;
use cjin_repo::FileStates;
use cjin_rows::{Row, WT};
use cjin_store::{Inventories, Observations, Receipts, RegistrationIndex, SavedRun};
use stand_ins::{ran, Repo};

const LOST: &str = "py:a/sub/::lost";
const HOLDER: &str = "a/test_gone.py";
const NAMED: &str = "a/test_gone.py declares no level";

fn holder_repo(sibling: Option<&str>) -> Repo {
    let mut repo = Repo::new();
    for file in ["a/sub/unit.py", HOLDER] {
        repo.states.insert(file.into(), "1".into());
    }
    if let Some(level) = sibling {
        repo.states.insert("a/sub/test_kept.py".into(), "1".into());
        repo.declared.push(("a/sub/test_kept.py".into(), level.into()));
        repo.outcomes.insert("py:a/sub/test_kept.py::test_kept".into(), "pass".into());
    }
    repo.base = repo.states.clone();
    repo.undeclared.push(HOLDER.into());
    repo.outcomes.insert(LOST.into(), "pass".into());
    repo.holders.insert(LOST.into(), HOLDER.into());
    repo
}

fn held_at(repo: &Repo, node: &str, level: &str, test: &str) -> bool {
    let receipt = repo.store.latest_receipt(node, level).unwrap();
    receipt.is_some_and(|r| r.tests.iter().any(|t| t.test == test))
}

#[test]
fn a_test_whose_holder_declares_no_level_runs_at_the_undeclared_levels() {
    for (row, sibling) in [("beside a declared zit file", Some("zit")), ("alone in its target", None)] {
        let mut repo = holder_repo(sibling);
        repo.edit("a/sub/unit.py", "2");
        let (report, proved) = repo.prove("rit", None, false, false);
        let text = report.text();
        proved.unwrap_or_else(|e| panic!("{row}: {e:?} {text}"));
        assert_eq!(report.exit, 0, "{row}: {text}");
        assert!(ran(&report).contains(&LOST.to_string()), "{row}: {text}");
        for (node, level, held) in [("zone:a", "zut", true), ("zone:a", "zit", false), (ROOT, "rit", true)] {
            assert_eq!(held_at(&repo, node, level, LOST), held, "{row} {node} {level}: {text}");
        }
        assert_eq!(report.findings.iter().filter(|f| f.contains(NAMED)).count(), 1, "{row}: {text}");
    }
}

#[test]
fn prove_holds_own_zone_result_after_declaration_only_edit() {
    let mut outcomes = Vec::new();
    for (row, edit_body, runs_again) in [
        ("declaration only", false, false),
        ("declaration plus another file's body", true, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            let test = "py:a/test_gone.py::test_gone";
            repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Missing)));
            repo.declared.push((HOLDER.into(), "zut".into()));
            repo.outcomes.insert(test.into(), "pass".into());
            repo.reads.insert(test.into(), vec![HOLDER.into()]);
            repo.blobs.insert("c0de01".into(), "# codechi:test zut\npass\n".into());
            repo.states.insert(HOLDER.into(), "c0de01".into());
            repo.base = repo.states.clone();
            repo.materialise();
            let (first, proved) = repo.prove("zut", Some("a"), false, true);
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {}", first.text()));
            assert!(ran(&first).contains(&test.to_string()), "{row}: {}", first.text());
            assert!(first.ran.iter().find(|r| r.case.id == test).unwrap().rows.iter()
                .any(|r| r.kind == cjin_rows::NODE && r.name == "zone:a"), "{row}: {}", first.text());
            assert!(held_at(&repo, "zone:a", "zut", test), "{row}: {}", first.text());
            let before = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            let text = "# codechi:test  zut\npass\n";
            repo.blobs.insert("c0de02".into(), text.into());
            repo.texts.insert(HOLDER.into(), text.into());
            repo.edit(HOLDER, "c0de02");
            std::fs::write(repo.top().join(HOLDER), text).unwrap();
            if edit_body {
                repo.edit("a/src.py", "body02");
                std::fs::write(repo.top().join("a/src.py"), "changed body\n").unwrap();
            }
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {}", report.text()));
            assert_eq!(ran(&report).contains(&test.to_string()), runs_again, "{row}: {}", report.text());
            if !runs_again {
                assert!(ran(&report).is_empty(), "{row}: {}", report.text());
            }
            assert!(held_at(&repo, "zone:a", "zut", test), "{row}: {}", report.text());
            let after = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            assert_ne!(before.code, after.code, "{row}");
            assert_eq!(after.code, FileStates(repo.states.clone()).code_hash(&["a".into()]), "{row}");
            assert_eq!(after.files.get(HOLDER).map(String::as_str), Some("c0de02"), "{row}");
        });
        outcomes.push((row, result.is_ok()));
    }
    assert!(outcomes.iter().all(|(_, passed)| *passed), "rows: {outcomes:?}");
}

#[test]
fn holding_keys_keeps_a_result_after_its_own_declaration_edit() {
    let mut outcomes = Vec::new();
    for (row, text, holds) in [
        ("declaration only", "# codechi:test  zut\npass\n", true),
        ("declaration and body", "# codechi:test  zut\npass\nx = 1\n", false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = holder_repo(None);
            repo.undeclared.clear();
            repo.declared.push((HOLDER.into(), "zut".into()));
            repo.inline.insert(LOST.into(), HOLDER.into());
            repo.blobs.insert("c0de01".into(), "# codechi:test zut\npass\n".into());
            repo.states.insert(HOLDER.into(), "c0de01".into());
            repo.base = repo.states.clone();
            repo.reads.insert(LOST.into(), vec![HOLDER.into(), "a/src.py".into()]);
            repo.materialise();
            let (first, proved) = repo.prove("rit", None, false, true);
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {}", first.text()));
            assert!(ran(&first).contains(&LOST.to_string()), "{row}: {}", first.text());
            let registrations = repo.store.registrations_of(&[LOST.into()]).unwrap();
            let stored: Vec<String> = registrations.by_test[LOST].keys().cloned().collect();
            assert_eq!(stored.len(), 1, "{row}: {stored:?}");
            repo.blobs.insert("c0de02".into(), text.into());
            repo.texts.insert(HOLDER.into(), text.into());
            repo.edit(HOLDER, "c0de02");
            std::fs::write(repo.top().join(HOLDER), text).unwrap();
            let states = FileStates(repo.states.clone());
            let keys = repo.with_world(|world| cjin_procedure::holding_keys(
                world.config, world.top, world.repo, &states, world.rows, world.runners, world.store, LOST,
            )).unwrap();
            assert_eq!(keys, if holds { stored } else { Vec::new() }, "{row}");
        });
        outcomes.push((row, result.is_ok()));
    }
    assert!(outcomes.iter().all(|(_, passed)| *passed), "rows: {outcomes:?}");
}

fn removed_line_repo() -> Repo {
    let mut repo = holder_repo(None);
    repo.undeclared.clear();
    repo.declared.push((HOLDER.into(), "zut".into()));
    repo.blobs.insert("c0de01".into(), "# codechi:test zut\npass\n".into());
    repo.states.insert(HOLDER.into(), "c0de01".into());
    repo.base = repo.states.clone();
    repo.reads.insert(LOST.into(), vec![HOLDER.into(), "a/src.py".into()]);
    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
    assert!(held_at(&repo, "zone:a", "zut", LOST) && !held_at(&repo, ROOT, "rit", LOST), "{}", first.text());
    repo.declared.retain(|(file, _)| file != HOLDER);
    repo.undeclared.push(HOLDER.into());
    repo.texts.insert(HOLDER.into(), "pass\n".into());
    repo.edit(HOLDER, "c0de02");
    repo
}

#[test]
fn removing_a_zit_line_runs_nothing_at_zit() {
    let sibling = "py:a/sub/test_kept.py::test_kept";
    let mut repo = holder_repo(Some("zit"));
    repo.undeclared.clear();
    repo.declared.push((HOLDER.into(), "zit".into()));
    repo.inline.insert(LOST.into(), HOLDER.into());
    repo.blobs.insert("c0de01".into(), "# codechi:test zit\npass\n".into());
    repo.states.insert(HOLDER.into(), "c0de01".into());
    repo.base = repo.states.clone();
    repo.reads.insert(LOST.into(), vec![HOLDER.into(), "a/src.py".into()]);
    repo.reads.insert(sibling.into(), vec![HOLDER.into(), "a/src.py".into()]);
    repo.reaches.insert(HOLDER.into(), vec!["a/sub/test_kept.py".into()]);
    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{e:?}{}", first.text()));
    assert!(held_at(&repo, "zone:a", "zit", LOST), "{}", first.text());
    assert!(!held_at(&repo, "zone:a", "zut", LOST), "{}", first.text());
    repo.declared.retain(|(file, _)| file != HOLDER);
    repo.undeclared.push(HOLDER.into());
    repo.texts.insert(HOLDER.into(), "pass\n".into());
    repo.edit(HOLDER, "c0de02");
    let (report, proved) = repo.prove("rit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?}{text}"));
    assert_eq!(report.exit, 0, "{text}");
    assert_eq!(ran(&report).iter().filter(|test| *test == LOST).count(), 1, "{text}");
    assert!(!ran(&report).contains(&sibling.to_string()), "{text}");
    assert!(held_at(&repo, "zone:a", "zut", LOST), "{text}");
    assert!(held_at(&repo, ROOT, "rit", LOST), "{text}");
}

#[test]
fn a_folder_test_whose_holder_declares_no_level_is_not_spared_with_its_folder() {
    let folder = "a/tests/suite/";
    let holder = "a/tests/suite/main.rs";
    let sibling = "rs:a/test/suite::sibling";
    let lost = "rs:a/test/suite::lost";
    let mut repo = Repo::new();
    repo.states.insert(holder.into(), "1".into());
    repo.states.insert("a/stable.txt".into(), "1".into());
    repo.base = repo.states.clone();
    repo.undeclared.push(holder.into());
    for test in [sibling, lost] {
        repo.outcomes.insert(test.into(), "pass".into());
        repo.inline.insert(test.into(), folder.into());
    }
    repo.holders.insert(lost.into(), holder.into());
    let rows = [Row::new(WT, "a/stable.txt", "1")];
    for (source, tests) in [("rs:a", vec![sibling.into(), lost.into()]), ("py:a", vec![])] {
        repo.store.save_inventory_needing(source, "listing", &rows, &tests, &[], None,
            &tests.iter().cloned().map(|test| (test, folder.into())).collect::<Vec<_>>()).unwrap();
    }
    repo.store.save_run(&SavedRun {
        test: sibling, key: "pass", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", output: "",
        caller: "prove", group: None, reason: None,
    }, &[]).unwrap();
    repo.reaches.insert("a/src.py".into(), vec![folder.into()]);
    repo.uncertain.push(folder.into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?}{text}"));
    assert!(ran(&report).contains(&lost.to_string()), "{text}");
}

#[test]
fn a_stored_failure_of_an_undeclared_test_is_picked_where_its_file_belongs() {
    let rows = [
        ("swift folder test, holder in zone a", "a/Tests/ShopTests/CartTests.swift",
         "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal", Some("a/Tests/ShopTests/"), "swift",
         &[("zone:a", "zut", "zone:a zut: receipt "), (ROOT, "rit", "repo rit: receipt ")][..], "has a stored disputed"),
        ("file-placed test in an undeclared file in zone a", "a/test_loose.py",
         "py:a/test_loose.py::test_loose", None, "pytest",
         &[("zone:a", "zut", "zone:a zut: receipt "), (ROOT, "rit", "repo rit: receipt ")][..], "has a stored disputed"),
        ("folder test whose undeclared holder is in no zone", "loose/tests/suite/main.rs",
         "rs:loose/test/suite::lost", Some("loose/tests/suite/"), "cargo",
         &[(ROOT, "rit", "repo rit: receipt ")][..], "has a stored fail not shown to hold"),
        ("swift folder test, holder in no zone", "loose/Tests/LooseTests/LooseTests.swift",
         "sw:loose/Tests/LooseTests/::LooseTests.LooseTests/testLoose", Some("loose/Tests/LooseTests/"), "swift-loose",
         &[(ROOT, "rit", "repo rit: receipt ")][..], "has a stored disputed"),
        ("swift folder test, holder declaring rit in no zone", "loose/Tests/KeptTests/KeptTests.swift",
         "sw:loose/Tests/KeptTests/::KeptTests.KeptTests/testKept", Some("loose/Tests/KeptTests/"), "swift-declared",
         &[(ROOT, "rit", "repo rit: receipt ")][..], "has a stored disputed"),
        ("file-placed test in a quiet zone", "a/test_loose.py",
         "py:a/test_loose.py::test_loose", None, "quiet",
         &[(ROOT, "rit", "repo rit: receipt ")][..], "has a stored disputed"),
    ];
    let mut failures = Vec::new();
    for (row, holder, test, folder, runner, nodes, finding) in rows {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            match runner {
                "swift" => repo.swift_roots = vec!["a".into()],
                "swift-loose" | "swift-declared" => repo.swift_roots.push("loose".into()),
                "cargo" => repo.cargo_roots.push("loose".into()),
                _ => {}
            }
            repo.states.insert(holder.into(), "1".into());
            repo.base = repo.states.clone();
            if runner == "swift-declared" {
                repo.declared.push((holder.into(), "rit".into()));
            } else {
                repo.undeclared.push(holder.into());
            }
            repo.outcomes.insert(test.into(), "pass".into());
            if let Some(folder) = folder {
                repo.inline.insert(test.into(), folder.into());
                repo.holders.insert(test.into(), holder.into());
            }
            let (first, proved) = repo.prove("rit", None, false, true);
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {}", first.text()));
            assert_eq!(first.exit, 0, "{row}: {}", first.text());
            assert!(ran(&first).contains(&test.to_string()), "{row}: {}", first.text());
            for (node, level, _) in nodes {
                let mut receipt = repo.store.latest_receipt(node, level).unwrap().unwrap();
                receipt.tests.clear();
                receipt.children.clear();
                repo.save_receipt_now(&receipt);
            }
            if runner == "quiet" {
                assert!(held_at(&repo, "zone:a", "zut", test), "{row}: {}", first.text());
                repo.edit("Makefile", "2");
            }
            let rows = [Row::new(WT, holder, "1")];
            repo.store.save_run(&SavedRun {
                test, key: "failure", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "fail", output: "",
                caller: "prove", group: None, reason: None,
            }, &[]).unwrap();
            let (report, proved) = repo.prove("rit", None, false, false);
            let text = report.text();
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {text}"));
            if runner == "quiet" {
                assert!(report.findings.iter().any(|line| line == "2 zones have no changed file and were not visited."), "{row}: {text}");
                assert!(text.lines().any(|line| line.starts_with(&format!("answered disputed {test} "))), "{row}: {text}");
                return;
            }
            for (_, _, prefix) in nodes {
                assert!(report.findings.iter().any(|line| line.starts_with(*prefix)
                    && line.contains(test) && line.contains(finding)), "{row} {prefix}: {text}");
            }
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn a_changed_undeclared_holder_in_no_zone_with_no_level_above_the_zones_is_named_and_left_out() {
    let holder = "loose/tests/suite/main.rs";
    let test = "rs:loose/test/suite::lost";
    let mut repo = Repo::new();
    repo.levels = Some(["zut", "zit"].map(String::from).to_vec());
    repo.cargo_roots.push("loose".into());
    repo.states.insert(holder.into(), "1".into());
    repo.base = repo.states.clone();
    repo.undeclared.push(holder.into());
    repo.outcomes.insert(test.into(), "pass".into());
    repo.inline.insert(test.into(), "loose/tests/suite/".into());
    repo.holders.insert(test.into(), holder.into());
    repo.edit(holder, "2");
    let (report, proved) = repo.prove("zit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?}{text}"));
    let findings: Vec<_> = report.findings.iter().filter(|finding| finding.contains(holder)).collect();
    assert_eq!(findings.len(), 1, "{text}");
    assert!(findings[0].contains("paths =") && findings[0].contains("level above the zones"), "{text}");
    assert!(!ran(&report).contains(&test.to_string()), "{text}");
    for level in ["zut", "zit"] {
        assert!(!held_at(&repo, ROOT, level, test), "{text}");
    }
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("1 test was left out")).count(), 1, "{text}");
    assert_eq!(report.exit, 0, "{text}");
}

#[test]
fn a_body_edit_of_an_undeclared_holder_runs_its_tests() {
    let mut repo = holder_repo(None);
    repo.edit(HOLDER, "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?} {text}"));
    assert_eq!(report.exit, 0, "{text}");
    assert!(ran(&report).contains(&LOST.to_string()), "{text}");
    assert!(held_at(&repo, "zone:a", "zut", LOST) && held_at(&repo, ROOT, "rit", LOST), "{text}");
}

#[test]
fn removing_only_the_holders_line_picks_its_tests_where_they_newly_belong() {
    let repo = removed_line_repo();
    let (report, proved) = repo.prove("rit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?} {text}"));
    assert_eq!(report.exit, 0, "{text}");
    assert_eq!(ran(&report).iter().filter(|t| *t == LOST).count(), 1, "{text}");
    assert!(held_at(&repo, "zone:a", "zut", LOST), "{text}");
    let root = repo.store.latest_receipt(ROOT, "rit").unwrap().unwrap();
    assert!(root.complete && root.tests.iter().any(|t| t.test == LOST), "{text}");
}

#[test]
fn removing_the_holders_line_with_a_stale_input_runs_at_the_kept_level() {
    let mut failures = Vec::new();
    for (row, body, change_read) in [
        ("holder body changed", "pass\nx = 1\n", false),
        ("another read changed", "pass\n", true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = removed_line_repo();
            let old = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap()
                .tests.into_iter().find(|test| test.test == LOST).unwrap().result;
            repo.texts.insert(HOLDER.into(), body.into());
            if change_read {
                repo.edit("a/src.py", "2");
            }
            let (report, proved) = repo.prove("rit", None, false, false);
            let text = report.text();
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {text}"));
            assert_eq!(report.exit, 0, "{row}: {text}");
            assert!(ran(&report).contains(&LOST.to_string()), "{row}: {text}");
            let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            let held = receipt.tests.iter().find(|test| test.test == LOST)
                .unwrap_or_else(|| panic!("{row}: no result held at zone:a zut: {text}"));
            assert_ne!(held.result, old, "{row}: held the old result at zone:a zut: {text}");
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn a_product_file_named_as_holder_keeps_the_product_path() {
    let unit = "rs:a/unit/a::inline::works";
    let mut repo = Repo::new();
    repo.states.insert("a/src/lib.rs".into(), "1".into());
    repo.base = repo.states.clone();
    repo.inline.insert(unit.into(), "a/src/".into());
    repo.outcomes.insert(unit.into(), "pass".into());
    repo.holders.insert(unit.into(), "a/src/lib.rs".into());
    repo.edit("a/src/lib.rs", "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?} {text}"));
    assert!(ran(&report).contains(&unit.to_string()), "{text}");
    assert!(held_at(&repo, "zone:a", "zut", unit) && held_at(&repo, ROOT, "rit", unit), "{text}");
    assert!(!report.findings.iter().any(|f| f.contains("a/src/lib.rs declares no level")), "{text}");
}

#[test]
fn declaration_only_edits_are_exempt_only_in_runner_listed_files() {
    let mut failures = Vec::new();
    for (row, file, ting_lists, own, reads_file, holds, picked) in [
        ("Ting lists a non-runner file", "a/product.txt", true, false, true, false, true),
        ("runner lists a file Ting does not", HOLDER, false, true, true, true, false),
        ("runner-listed file read by another test", HOLDER, false, false, true, true, false),
        ("product file is the test's own file", "a/product.txt", false, true, true, false, true),
        ("product file changes the zone claim", "a/product.txt", false, false, false, false, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = holder_repo(None);
            if own {
                repo.undeclared.clear();
                repo.inline.insert(LOST.into(), file.into());
                repo.holders.insert(LOST.into(), file.into());
            } else {
                repo.inline.insert(LOST.into(), HOLDER.into());
            }
            if !reads_file {
                repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Missing)));
            }
            if holds {
                repo.undeclared.clear();
            }
            if ting_lists {
                repo.declared.push((file.into(), "zut".into()));
            }
            repo.blobs.insert("c0de01".into(), "# codechi:test zut\npass\n".into());
            repo.states.insert(file.into(), "c0de01".into());
            repo.base = repo.states.clone();
            repo.reads.insert(LOST.into(), if reads_file { vec![file.into()] } else { vec![HOLDER.into()] });
            repo.reaches.insert(file.into(), vec![if own { file.into() } else { HOLDER.into() }]);
            repo.materialise();
            let (first, proved) = repo.prove("rit", None, false, true);
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {}", first.text()));
            let run = first.ran.iter().find(|r| r.case.id == LOST).unwrap_or_else(|| panic!("{row}: {}", first.text()));
            if !reads_file {
                assert!(run.rows.iter().any(|r| r.kind == cjin_rows::NODE && r.name == "zone:a"), "{row}");
            }
            assert_eq!(run.rows.iter().any(|r| r.kind == WT && r.name == file), reads_file, "{row}");
            assert!(held_at(&repo, "zone:a", "zut", LOST), "{row}: {}", first.text());
            let before = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap()
                .tests.into_iter().find(|t| t.test == LOST).unwrap().result;
            let registrations = repo.store.registrations_of(&[LOST.into()]).unwrap();
            let stored: Vec<String> = registrations.by_test[LOST].keys().cloned().collect();
            assert_eq!(stored.len(), 1, "{row}: {stored:?}");
            let text = "# codechi:test  zut\npass\n";
            repo.blobs.insert("c0de02".into(), text.into());
            repo.texts.insert(file.into(), text.into());
            repo.edit(file, "c0de02");
            std::fs::write(repo.top().join(file), text).unwrap();
            let states = FileStates(repo.states.clone());
            let keys = repo.with_world(|world| cjin_procedure::holding_keys(
                world.config, world.top, world.repo, &states, world.rows, world.runners, world.store, LOST,
            )).unwrap();
            let (report, proved) = repo.prove("rit", None, false, false);
            proved.unwrap_or_else(|e| panic!("{row}: {e:?} {}", report.text()));
            assert_eq!((keys, ran(&report).contains(&LOST.to_string())),
                (if holds { stored } else { Vec::new() }, picked), "{row}: {}", report.text());
            if holds {
                assert!(ran(&report).is_empty(), "{row}: {}", report.text());
                let after = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap()
                    .tests.into_iter().find(|t| t.test == LOST).unwrap().result;
                assert_eq!(after, before, "{row}: {}", report.text());
            }
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn a_kept_rit_holder_missing_from_tings_list_runs_at_rit() {
    let test = "rs:a/test/suite::works";
    let holder = "a/tests/suite/main.rs";
    let mut repo = Repo::new();
    repo.states.insert(holder.into(), "1".into());
    repo.base = repo.states.clone();
    repo.texts.insert(holder.into(), "// codechi:test rit\n".into());
    repo.outcomes.insert(test.into(), "pass".into());
    repo.inline.insert(test.into(), "a/tests/suite/".into());
    repo.holders.insert(test.into(), holder.into());
    repo.edit(holder, "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?} {text}"));
    assert_eq!(report.exit, 0, "{text}");
    assert!(ran(&report).contains(&test.to_string()), "{text}");
    assert!(held_at(&repo, ROOT, "rit", test) && !held_at(&repo, "zone:a", "zut", test), "{text}");
}

#[test]
fn a_kept_rit_holder_runs_its_placed_and_unplaced_tests_at_rit_in_either_listing_order() {
    let holder = "a/tests/suite/main.rs";
    let mut failures = Vec::new();
    for (order, placed, sibling) in [
        ("placed first", "rs:a/test/suite::a_placed", "rs:a/test/suite::b_sibling"),
        ("sibling first", "rs:a/test/suite::b_placed", "rs:a/test/suite::a_sibling"),
    ] {
        let mut repo = Repo::new();
        repo.states.insert(holder.into(), "1".into());
        repo.base = repo.states.clone();
        repo.texts.insert(holder.into(), "// codechi:test rit\n".into());
        for test in [placed, sibling] {
            repo.outcomes.insert(test.into(), "pass".into());
        }
        repo.inline.insert(placed.into(), holder.into());
        repo.inline.insert(sibling.into(), "a/tests/suite/".into());
        repo.holders.insert(sibling.into(), holder.into());
        repo.edit(holder, "2");
        let (report, proved) = repo.prove("rit", None, false, false);
        let text = report.text();
        let ran = ran(&report);
        for test in [placed, sibling] {
            if proved.is_err() || !ran.contains(&test.to_string())
                || !held_at(&repo, ROOT, "rit", test) || held_at(&repo, "zone:a", "zut", test) {
                failures.push(format!("{order}: {test}: ran {ran:?}; {proved:?}; {text}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
