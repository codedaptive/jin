// codechi:test zut
use crate::runner_kinds::runner_kinds;
use crate::RunnerConfig;
use std::collections::BTreeMap;

#[test]
fn maps_runner_names_to_kinds() {
    for (runners, expected) in [
        (vec![], BTreeMap::new()),
        (
            vec![
                RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec![], program: None },
                RunnerConfig { name: "sw".into(), kind: "swift".into(), roots: vec![], program: None },
            ],
            BTreeMap::from([("rs".into(), "cargo".into()), ("sw".into(), "swift".into())]),
        ),
    ] {
        assert_eq!(runner_kinds(&runners), expected, "{runners:?}");
    }
}
