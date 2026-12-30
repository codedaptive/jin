use super::made_path::made_path;
use cjin_rows::RunEvidence;
use std::path::Path;

#[test]
fn only_resolved_creations_and_rename_destinations_make_a_path() {
    let run = RunEvidence {
        created: ["new".into(), "unknown".into()].into(),
        removed: ["gone".into()].into(),
        renamed: [("to".into(), "from".into())].into(),
        unresolved: ["unknown".into()].into(),
    };
    for (name, made) in [("new", true), ("unknown", false), ("gone", false), ("to", true), ("from", false)] {
        assert_eq!(made_path(Path::new(name), &run), made, "{name}");
    }
}
