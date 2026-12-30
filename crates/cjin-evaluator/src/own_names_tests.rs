use super::own_names::own_names;
use cjin_rows::RunEvidence;
use std::collections::BTreeSet;
use std::path::PathBuf;

#[test]
fn resolved_names_include_each_side_of_a_rename_independently() {
    let run = RunEvidence {
        created: ["new".into()].into(),
        removed: ["gone".into()].into(),
        renamed: [("to".into(), "unknown-source".into()), ("unknown-destination".into(), "from".into())].into(),
        unresolved: ["unknown-source".into(), "unknown-destination".into()].into(),
    };
    let expected = ["new", "gone", "to", "from"].map(PathBuf::from);
    assert_eq!(own_names(&run).cloned().collect::<BTreeSet<_>>(), BTreeSet::from(expected));
}
