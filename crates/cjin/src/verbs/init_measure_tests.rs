// codechi:test zut
use super::init_added::added;
use super::init_ceiling::ceiling;
use super::init_measure::measure;
use super::init_progress::Progress;
use super::init_questions::questions;
use cjin_cases::{path_within, ZoneConfig};
use cjin_ting::{Note, Passage, Reach, TestFile, Ting, TingError};
use cjin_zonemap::{placements, Survey};
use std::cell::Cell;
use std::collections::BTreeMap;
use super::ting_fault::TingFault;
use std::path::Path;

#[derive(Default)]
struct Counting {
    calls: Cell<usize>,
    notes: Vec<Note>,
    users: BTreeMap<String, Vec<String>>,
    name_only: Vec<String>,
}

impl Ting for Counting {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> {
        Ok(vec![])
    }

    fn reach(&self, _: &[String]) -> Result<Reach, TingError> {
        Ok(Reach::default())
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }

    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        self.calls.set(self.calls.get() + cjin_ting_cli::path_globs(among).len());
        let mut reach = Reach { notes: self.notes.clone(), ..Reach::default() };
        reach.uncertain.extend(self.name_only.iter().filter(|test| among.iter().any(|p| path_within(p, test))).cloned());
        for (zone, users) in &self.users {
            if files.iter().any(|file| path_within(zone, file)) {
                reach.tests.extend(users.iter().filter(|test| among.iter().any(|p| path_within(p, test)))
                    .map(|test| (test.clone(), None)));
            }
        }
        Ok(reach)
    }
}

#[test]
fn incomplete_index_is_a_tool_fault() {
    let stub = Counting {
        notes: vec![Note { kind: "incomplete-index".into(), detail: "missing src".into() }],
        ..Counting::default()
    };
    let mut survey = Survey::default();
    survey.zones.push(ZoneConfig { name: "pkg".into(), paths: vec!["pkg".into()] });
    survey.files.push("pkg/mod_a.py".into());
    let fault = TingFault { top: Path::new("/r"), command: "cjin init --undeclared", left_out: &Default::default() };
    let error = Progress::around(|progress| {
        measure(&stub, &fault, &mut survey, &Default::default(),
            &[("pkg".into(), vec!["tests".into()])], progress)
    }).unwrap_err();
    assert_eq!(error, "4:Ting is not ready for /r: Ting's index is incomplete: missing src. Nothing was written.\n\
        tool fault: ting-not-ready; slower path: cjin init --undeclared once Ting is ready, or a jin.toml written by hand");
}

#[test]
fn measure_ignores_a_stale_note_naming_only_left_out_files() {
    for (row, path) in [("left-out file", "zone_b/left.rs"), ("under a left-out folder", "zone_b")] {
        let stub = Counting {
            notes: vec![Note {
                kind: "stale".into(),
                detail: "1 files differ on disk from the index: zone_b/left.rs".into(),
            }],
            ..Counting::default()
        };
        let mut survey = Survey::default();
        survey.zones.push(ZoneConfig { name: "pkg".into(), paths: vec!["pkg".into()] });
        survey.files.push("pkg/mod_a.py".into());
        let left_out = [path.into()].into();
        let fault = TingFault { top: Path::new("/r"), command: "cjin init", left_out: &left_out };
        let result = Progress::around(|progress| {
            measure(&stub, &fault, &mut survey, &Default::default(),
                &[("pkg".into(), vec!["tests".into()])], progress)
        });
        assert_eq!(result, Ok(vec![]), "{row}");
    }
}

#[test]
fn placing_individual_pytest_files_keeps_both_passes_within_the_stated_budget() {
    let mut survey = Survey::default();
    let mut stub = Counting::default();
    for n in 0..12 {
        let name = format!("pkg{n:02}");
        survey.units.push((name.clone(), None));
        survey.zones.push(ZoneConfig { name: name.clone(), paths: vec![name.clone()] });
        survey.files.extend([format!("{name}/mod_a.py"), format!("{name}/mod_b.py")]);
        let users: Vec<String> = (0..110)
            .map(|i| format!("tests/test_{name}_{}_{i:04}.py", "x".repeat(40)))
            .collect();
        survey.tests.extend(users.iter().cloned());
        survey.files.extend(users.iter().cloned());
        stub.users.insert(name, users);
    }
    let tests = survey.tests.clone();
    let questions = questions(&survey, &tests);
    assert_eq!(ceiling(&questions), 12);
    let fault = TingFault { top: Path::new("."), command: "cjin init", left_out: &Default::default() };
    let result = Progress::around(|progress| -> Result<_, String> {
        measure(&stub, &fault, &mut survey, &tests, &questions, progress)?;
        assert_eq!(progress.calls(), 12);
        let (placed, _) = placements(&survey, &tests);
        let count = placed.len();
        for (name, path) in &placed {
            let zone = survey.zones.iter_mut().find(|z| &z.name == name).ok_or_else(|| name.clone())?;
            zone.paths.push(path.clone());
        }
        survey.notes.clear();
        let more = added(&questions, &placed);
        let again: Vec<_> = questions.iter().chain(&more).cloned().collect();
        assert!(more.is_empty());
        assert_eq!(ceiling(&again), 12);
        measure(&stub, &fault, &mut survey, &tests, &again, progress)?;
        Ok((count, progress.calls()))
    });
    assert_eq!(result, Ok((1320, 24)));
    assert_eq!(stub.calls.get(), 24);
}

#[test]
fn swift_target_dependencies_place_tests_but_name_only_uses_do_not() -> Result<(), String> {
    let price = "Tests/CoreTests/PriceTests.swift";
    let cart = "Tests/ShopTests/CartTests.swift";
    let checkout = "Tests/StoreTests/CheckoutTests.swift";
    let stub = Counting { name_only: [price, cart, checkout].map(String::from).into(), ..Counting::default() };
    for (targets, shop_inside) in [(false, false), (true, false), (true, true)] {
        let tests: std::collections::BTreeSet<_> = stub.name_only.iter().cloned().collect();
        let mut survey = Survey {
            zones: vec![
                ZoneConfig { name: "Core".into(), paths: vec!["Sources/Core".into()] },
                ZoneConfig { name: "Shop".into(), paths: vec!["Sources/Shop".into()] },
            ],
            files: ["Sources/Core/Price.swift", "Sources/Shop/Cart.swift", price, cart, checkout].map(String::from).into(),
            units: vec![
                ("Sources/Core".into(), Some(vec![])),
                ("Sources/Shop".into(), Some(vec!["Sources/Core".into()])),
                ("Tests/CoreTests".into(), Some(vec!["Sources/Core".into()])),
                ("Tests/ShopTests".into(), Some(vec!["Sources/Shop".into()])),
                ("Tests/StoreTests".into(), Some(vec!["Sources/Core".into(), "Sources/Shop".into()])),
            ],
            tests: tests.clone(),
            ..Survey::default()
        };
        if targets {
            survey.test_units = ["Tests/CoreTests", "Tests/ShopTests", "Tests/StoreTests"].map(String::from).into();
        }
        if shop_inside {
            survey.zones[1].paths.push("Tests/ShopTests".into());
        }
        let asks = questions(&survey, &tests);
        let fault = TingFault { top: Path::new("."), command: "cjin init", left_out: &Default::default() };
        Progress::around(|progress| measure(&stub, &fault, &mut survey, &tests, &asks, progress))?;
        let (placed, outside) = placements(&survey, &tests);
        if !targets {
            assert!(placed.is_empty());
            assert!(survey.uncertain["Shop"].contains(cart));
        } else if shop_inside {
            assert!(!survey.used["Shop"].contains(cart));
            assert_eq!(cjin_zonemap::proposed_level(&survey, cart, false, "zut", "zit", "rit"), "zit");
        } else {
            assert_eq!(placed, [("Core".into(), "Tests/CoreTests".into()), ("Shop".into(), "Tests/ShopTests".into())]);
            assert_eq!(outside, [(checkout.into(), vec!["Core".into(), "Shop".into()])]);
            assert_eq!(survey.uncertain["Shop"], [price.to_string()].into());
        }
    }
    Ok(())
}
