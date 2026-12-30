// codechi:test zit
mod stand_ins;
use cjin_cases::{FileRole, FileRoles};
use cjin_repo::FileStates;
use cjin_store::{History, Inventories, Receipts};
use stand_ins::Repo;

#[test]
fn a_fresh_prove_writes_roles_and_inventory_key_in_its_listing_note() {
    let repo = Repo::new();
    repo.materialise();
    let (report, result) = repo.prove("rit", None, false, true);
    result.unwrap_or_else(|e| panic!("{e:?} {}", report.text()));
    let note = repo.store.findings().unwrap().into_iter().rev().find(|(kind, message)|
        kind == cjin_store::LISTING_NOTE_KIND && message.starts_with("py:a\t")).unwrap().1;
    let fields: Vec<_> = note.split('\t').collect();
    let code = FileStates(repo.states.clone()).code_hash(&["a".into()]);
    assert_eq!(fields.len(), 6, "{note:?}");
    assert_eq!(fields[1], code);
    assert_eq!(fields[2], "");
    let roles = FileRoles([
        ("a/test_one.py".into(), FileRole::TestFile),
        ("a/test_three.py".into(), FileRole::TestFile),
        ("a/test_two.py".into(), FileRole::TestFile),
    ].into());
    assert_eq!(fields[3], roles.note_field());
    let mut free = FileStates(repo.states.clone());
    for (file, text) in [
        ("a/test_one.py", "# codechi:test zut\npass\n"),
        ("a/test_three.py", "# codechi:test zut\npass\n"),
        ("a/test_two.py", "# codechi:test zit\npass\n"),
    ] {
        free.0.insert(file.into(), cjin_rows::declaration_free_hash(text.as_bytes()));
    }
    assert_eq!(fields[4], free.code_hash(&["a".into()]));
    assert_eq!(fields[5], repo.store.inventories_of("py:a").unwrap().last().unwrap().key);
}

#[test]
fn old_top_source_does_not_answer_a_fresh_listing() {
    let mut repo = Repo::new();
    repo.roots = vec![".".into()];
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py"]);
    repo.store.save_inventory_needing(
        "py:", "old", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1")],
        &tests, &[], None, &test_files,
    ).unwrap();

    let (report, result) = repo.prove("rit", None, false, true);
    result.unwrap();
    assert!(repo.listed.lock().unwrap().iter().any(|source| source == "py:."), "{}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == "py:top/test_all.py::test_all"), "{}", report.text());
    let written = repo.store.inventories_of("py:.").unwrap();
    assert!(written.iter().any(|inventory| inventory.tests.iter().any(|test| test == "py:top/test_all.py::test_all")));
    let old = repo.store.inventories_of("py:").unwrap();
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].key, "old");
    assert_eq!(old[0].rows, [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1")]);
    assert_eq!(old[0].tests, ["py:a/test_one.py::test_one"]);
    assert!(old[0].ignored.is_empty());
    assert!(old[0].needs_features.is_none());
}

macro_rules! skipped_listing_rows {
    ($( $test:ident: ($name:literal, $source:literal, $has_failure:literal) ),+ $(,)?) => {
        $(#[test]
        fn $test() {
            let (name, source, has_failure) = ($name, $source, $has_failure);
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            repo.edit("a/src.py", "2");
            if source == "sw:a" {
                repo.swift_roots = vec!["a".into()];
                for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
                    for map in [&mut repo.states, &mut repo.base] {
                        map.insert(file.into(), "1".into());
                    }
                }
                repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
                let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
                repo.outcomes.insert(test.clone(), "pass".into());
                repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
                repo.compiled.insert(test, vec!["a/Sources/Cart.swift".into()]);
                repo.edit("a/Tests/ShopTests/CartTests.swift", "2");
                repo.failing.push(source.into());
            } else if name == "tool fault" {
                repo.faulting.push(source.into());
            } else {
                repo.untraced_once.push(source.into());
            }
            if has_failure {
                repo.store.save_failed_inventory(source, "older-failure", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1")], "1:cannot list a").unwrap();
            }
            cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), source, Some("cannot list a")).unwrap();
            let notes = repo.store.findings().unwrap();
            let (report, result) = repo.prove("zut", Some("a"), false, true);
            result.unwrap();
            let after = repo.store.findings().unwrap();
            if has_failure {
                repo.edit("a/src.py", "1");
            }
            repo.edit("Makefile", "2");
            let (later, result) = repo.prove("zut", Some("a"), true, true);
            result.unwrap();
            let finding = format!("the last listing of {source} failed");
            assert_eq!(later.findings.iter().any(|line| line.contains(&finding)), has_failure, "{name}: {}", later.text());
            let old: Vec<_> = notes.iter().filter(|(kind, note)| kind == cjin_store::LISTING_NOTE_KIND && note.starts_with(&format!("{source}\t"))).collect();
            let kept: Vec<_> = after.iter().filter(|(kind, note)| kind == cjin_store::LISTING_NOTE_KIND && note.starts_with(&format!("{source}\t"))).collect();
            assert_eq!(old.len(), 1, "{name}");
            assert_eq!(kept.len(), 2, "{name}: {kept:?}");
            assert_eq!(kept[0], old[0], "{name}");
            let fields: Vec<_> = kept[1].1.split('\t').collect();
            assert_eq!(fields.len(), 3, "{name}: {:?}", kept[1]);
            assert_eq!(fields[1], "unreadable:none", "{name}");
            let why = match name {
                "tracer fault" => "listing pending",
                "tool fault" => "listing-timeout",
                _ => "a cannot be listed",
            };
            assert!(fields[2].contains(why), "{name}: {:?}", kept[1]);
            assert!(!report.findings.iter().any(|line| line.contains(&finding)), "{name}: {}", report.text());
            assert!(repo.listed.lock().unwrap().iter().any(|listed| listed == source), "{name}: {}", report.text());
            match name {
                "tracer fault" => assert!(report.ran.iter().any(|run| run.case.id == "py:a/test_one.py::test_one"), "{name}: {}", report.text()),
                "tool fault" => assert!(report.text().contains("listing-timeout"), "{name}: {}", report.text()),
                _ => assert!(report.text().contains("a cannot be listed"), "{name}: {}", report.text()),
            }
        })+
    };
}

skipped_listing_rows! {
    skipped_listing_tracer_fault_note_only: ("tracer fault", "py:a", false),
    skipped_listing_tool_fault_note_only: ("tool fault", "py:a", false),
    skipped_listing_swift_failed_note_only: ("swift failed", "sw:a", false),
    skipped_listing_tracer_fault_with_failed_inventory: ("tracer fault", "py:a", true),
    skipped_listing_tool_fault_with_failed_inventory: ("tool fault", "py:a", true),
    skipped_listing_swift_failed_with_failed_inventory: ("swift failed", "sw:a", true),
}

#[test]
fn tracer_fault_before_a_stop_does_not_reuse_an_older_failure() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.edit("a/src.py", "2");
    let (initial, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
    repo.listed.lock().unwrap().clear();
    repo.edit("b/src.py", "2");
    repo.store.save_failed_inventory("py:a", "failure", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1")], "1:cannot list a").unwrap();
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:a", Some("cannot list a")).unwrap();
    repo.untraced_once.push("py:a".into());
    repo.stopping.push("py:b".into());

    let (report, result) = repo.prove("rit", None, false, false);
    result.unwrap();
    let listed = repo.listed.lock().unwrap();
    let a = listed.iter().position(|source| source == "py:a").unwrap();
    let b = listed.iter().position(|source| source == "py:b").unwrap();
    assert!(a < b, "{listed:?}: {}", report.text());
    assert!(report.text().contains("stopped"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("the last listing of py:a failed")), "{}", report.text());
    assert!(!report.not_run.iter().any(|line| line.contains("zone:a") && line.contains("listing of py:a failed")), "{}", report.text());
    assert!(report.receipts.iter().any(|line| line.starts_with("zone:a zut:") && line.contains(" holds")), "{}", report.text());
}

macro_rules! failed_untraced_listing_rows {
    ($( $test:ident: ($name:literal, $source:literal) ),+ $(,)?) => {
        $(#[test]
        fn $test() {
            let (name, source) = ($name, $source);
            let mut repo = Repo::new();
            if source == "sw:a" {
                repo.swift_roots = vec!["a".into()];
                for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
                    for map in [&mut repo.states, &mut repo.base] {
                        map.insert(file.into(), "1".into());
                    }
                }
                repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
                let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
                repo.outcomes.insert(test.clone(), "pass".into());
                repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
                repo.compiled.insert(test, vec!["a/Sources/Cart.swift".into()]);
                repo.failing.push(source.into());
                repo.edit("a/Tests/ShopTests/CartTests.swift", "2");
            } else {
                repo.untraced_once.push(source.into());
                repo.edit("a/src.py", "2");
            }
            let (proof, _) = repo.prove("zut", Some("a"), false, source == "sw:a");
            assert!(repo.listed.lock().unwrap().iter().any(|listed| listed == source),
                "{name}: {source} was not listed in the proof: {}", proof.text());
            let (plan, _) = repo.prove("zut", Some("a"), true, source == "sw:a");
            let forbidden = format!("the last listing of {source} failed");
            assert!(!plan.findings.iter().any(|finding| finding.contains(&forbidden)),
                "{name}: plan retained {forbidden}: {}", plan.text());
            let notes = repo.store.findings().unwrap();
            let note = notes.iter().rev().find(|(kind, note)| kind == cjin_store::LISTING_NOTE_KIND && note.starts_with(&format!("{source}\t")))
                .unwrap_or_else(|| panic!("{name}: no listing note for {source}: {notes:?}"));
            let fields: Vec<_> = note.1.split('\t').collect();
            assert_eq!(fields.len(), 3, "{name}: {note:?}");
            assert_eq!(fields[1], "unreadable:none", "{name}");
            let why = if source == "sw:a" { "a cannot be listed" } else { "listing pending" };
            assert!(fields[2].contains(why), "{name}: {note:?}");
        })+
    };
}

failed_untraced_listing_rows! {
    failed_untraced_listing_swift: ("swift failed", "sw:a"),
    failed_untraced_listing_tracer_fault: ("tracer fault", "py:a"),
}
