// codechi:test zut
use super::init_added::added;
use super::init_measure::measure;
use super::init_progress::Progress;
use cjin_cases::{path_within, ZoneConfig};
use cjin_ting::{Passage, Reach, TestFile, Ting, TingError};
use cjin_zonemap::Survey;
use std::collections::BTreeSet;
use super::ting_fault::TingFault;
use std::path::Path;

struct WebUse;

impl Ting for WebUse {
    fn test_files(&self, _: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
        Ok(vec![])
    }

    fn reach(&self, _: &[String]) -> Result<Reach, TingError> {
        Ok(Reach::default())
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }

    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        let mut reach = Reach::default();
        if files.iter().any(|f| f == "web/b.py") && among.iter().any(|p| path_within(p, "lib/test_top.py")) {
            reach.tests.insert("lib/test_top.py".into(), None);
        }
        Ok(reach)
    }
}

#[test]
fn wider_placement_keeps_the_use_outside_the_original_folder() -> Result<(), cjin_runner::RunFault> {
    let tests = BTreeSet::from([String::from("lib/test_top.py"), String::from("lib/tests/test_x.py")]);
    let mut survey = Survey {
        zones: vec![
            ZoneConfig { name: "core".into(), paths: vec!["core".into()], shared: false },
            ZoneConfig { name: "web".into(), paths: vec!["web".into()], shared: false },
        ],
        files: vec!["core/a.py".into(), "web/b.py".into()],
        ..Survey::default()
    };
    survey.files.extend(tests.iter().cloned());
    let questions = vec![
        ("core".into(), vec!["web".into(), "lib/tests".into()]),
        ("web".into(), vec!["core".into(), "lib/tests".into()]),
    ];
    let placed = [("core".into(), "lib".into())];
    let more = added(&questions, &placed);
    assert_eq!(more, vec![("web".into(), vec!["lib".into()])]);
    survey.zones[0].paths.push("lib".into());
    let again: Vec<_> = questions.into_iter().chain(more).collect();
    let fault = TingFault { top: Path::new("."), command: "cjin init", left_out: &Default::default() };
    Progress::around(|progress| measure(&WebUse, &fault, &mut survey, &tests, &again, progress))?;
    assert!(survey.used["web"].contains("lib/test_top.py"));
    Ok(())
}
