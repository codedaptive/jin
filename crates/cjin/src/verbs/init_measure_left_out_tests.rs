// codechi:test zut
use super::init_measure::measure;
use super::init_progress::Progress;
use super::init_questions::questions;
use cjin_cases::ZoneConfig;
use cjin_ting::{Note, Passage, Reach, TestFile, Ting, TingError};
use cjin_zonemap::Survey;
use std::collections::BTreeSet;
use std::path::Path;

struct Answer(Reach);

impl Ting for Answer {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> {
        Ok(vec![])
    }

    fn reach(&self, _: &[String]) -> Result<Reach, TingError> {
        Ok(Reach::default())
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }

    fn dependents(&self, _: &[String], _: &[String]) -> Result<Reach, TingError> {
        Ok(self.0.clone())
    }
}

#[test]
fn measure_ignores_only_stale_files_left_out_of_the_checkout() {
    let note = |file: &str| Note { kind: "stale".into(), detail: format!("1 files differ on disk from the index: {file}") };
    for (name, stale, notes, omitted, ready) in [
        ("left-out file", vec!["zone_b/left.rs".into()], vec![], "zone_b/left.rs", true),
        ("note under left-out folder", vec![], vec![note("zone_b/left.rs")], "zone_b", true),
        ("kept file", vec!["zone_b/kept.rs".into()], vec![], "zone_b/left.rs", false),
        ("kept file in note", vec![], vec![note("zone_b/kept.rs")], "zone_b/left.rs", false),
    ] {
        let tests = BTreeSet::from(["checks/test.rs".into()]);
        let mut survey = Survey {
            zones: vec![
                ZoneConfig { name: "a".into(), paths: vec!["zone_a".into()] },
                ZoneConfig { name: "checks".into(), paths: vec!["checks".into()] },
            ],
            files: vec!["zone_a/lib.rs".into(), "checks/test.rs".into()],
            ..Survey::default()
        };
        let answer = Answer(Reach { tests: [("checks/test.rs".into(), None)].into(), stale, notes, ..Reach::default() });
        let asks = questions(&survey, &tests);
        let result = Progress::around(|progress| {
            measure(&answer, Path::new("."), &[omitted.into()].into(), &mut survey, &tests, &asks, progress)
        });
        if ready {
            assert_eq!(result, Ok(vec![]), "{name}");
            assert_eq!(survey.used.get("a"), Some(&tests), "{name}");
        } else {
            assert!(matches!(&result, Err(e) if e.starts_with("3:") && e.contains("zone_b/kept.rs")), "{name}: {result:?}");
        }
    }
}
