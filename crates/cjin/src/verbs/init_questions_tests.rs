// codechi:test zut
use super::init_questions::questions;
use cjin_cases::ZoneConfig;
use cjin_zonemap::Survey;
use std::collections::BTreeSet;

#[test]
fn each_question_lists_other_zones_in_order_then_loose_folders() {
    let mut survey = Survey {
        zones: vec![
            ZoneConfig { name: "web".into(), paths: vec!["src/web".into(), "assets".into()], shared: false },
            ZoneConfig { name: "core".into(), paths: vec!["src/core".into()], shared: false },
            ZoneConfig { name: "api".into(), paths: vec!["api".into()], shared: false },
        ],
        files: vec!["src/web/app.py".into(), "src/core/lib.py".into(), "api/server.py".into()],
        ..Survey::default()
    };
    let tests = BTreeSet::from([
        String::from("src/core/test_lib.py"),
        String::from("tests/test_app.py"),
        String::from("tests/unit/test_server.py"),
        String::from("src/checks/test_core.py"),
    ]);
    survey.files.extend(tests.iter().cloned());
    let actual = questions(&survey, &tests);
    let expected = [
        ("web", vec!["src/core", "api", "src/checks", "tests"]),
        ("core", vec!["src/web", "assets", "api", "src/checks", "tests"]),
        ("api", vec!["src/web", "assets", "src/core", "src/checks", "tests"]),
    ];
    assert_eq!(actual.len(), expected.len());
    for ((name, among), (zone, paths)) in actual.into_iter().zip(expected) {
        assert_eq!(name, zone);
        assert_eq!(among, paths, "{zone}");
    }
}
