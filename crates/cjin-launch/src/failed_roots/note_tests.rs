// codechi:test zut
use crate::failed_roots::FailedRoots;
use cjin_cases::{TestCase, TestKind, ToolFault};
use std::collections::BTreeMap;

#[test]
fn a_noted_fatal_ends_its_root_its_runner_or_neither() {
    let (no_temp, cause) = ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
    let roots = BTreeMap::from([("a".into(), "R".into()), ("b".into(), "R".into()), ("c".into(), "S".into())]);
    let in_runner = |id: &str, runner: &str| TestCase { id: id.into(), runner: runner.into(), kind: TestKind::Pytest { node: id.into() } };
    let (a, b, c) = (in_runner("a", "A"), in_runner("b", "B"), in_runner("c", "A"));
    for (label, line, root_ends, runner_ends) in [
        ("failed build", "1:build".to_string(), true, false),
        ("too many results", ToolFault::internal().error("a: the runner handed back 2 results for 1 test"), false, true),
        ("no temp folder", no_temp.error(&cause), false, false),
        ("store not ready", "4:store unusable for this call: read failed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".to_string(), false, false),
    ] {
        let failed = FailedRoots::new(&roots);
        failed.note(&a, &line);
        assert_eq!(failed.contains(&b), root_ends, "{label}: same root, other runner");
        assert_eq!(failed.contains(&c), runner_ends, "{label}: same runner, other root");
    }
}
