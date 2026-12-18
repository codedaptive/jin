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
use std::path::Path;

#[derive(Default)]
struct Counting {
    calls: Cell<usize>,
    notes: Vec<Note>,
    users: BTreeMap<String, Vec<String>>,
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
    let error = Progress::around(|progress| {
        measure(&stub, Path::new("/r"), "cjin init --undeclared", &mut survey, &Default::default(),
            &[("pkg".into(), vec!["tests".into()])], progress)
    }).unwrap_err();
    assert_eq!(error, "4:Ting is not ready for /r: Ting's index is incomplete: missing src. Nothing was written.\n\
        tool fault: ting-not-ready; slower path: cjin init --undeclared once Ting is ready, or a jin.toml written by hand");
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
    let top = Path::new(".");
    let result = Progress::around(|progress| -> Result<_, String> {
        measure(&stub, top, "cjin init", &mut survey, &tests, &questions, progress)?;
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
        measure(&stub, top, "cjin init", &mut survey, &tests, &again, progress)?;
        Ok((count, progress.calls()))
    });
    assert_eq!(result, Ok((1320, 24)));
    assert_eq!(stub.calls.get(), 24);
}
