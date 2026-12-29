// codechi:test zut
use crate::{artifacts::Artifacts, products::Producer, snapshot::stamp};
use serde_json::json;

#[test]
fn forget_rebuilt_keeps_unselected_harnesses() {
    let dir = tempfile::tempdir().unwrap();
    let ws = dir.path().join("workspace");
    let other = dir.path().join("other");
    let mut artifacts = Artifacts::default();
    for (root, workspace) in [("a", &ws), ("b", &ws), ("c", &other)] {
        let path = dir.path().join(root);
        std::fs::write(&path, root).unwrap();
        let message = json!({
            "reason": "compiler-artifact", "target": {"name": root, "kind": ["lib"]},
            "profile": {"test": true}, "executable": path
        });
        let producer = Producer::new(root, workspace, &message, &path, dir.path(), dir.path()).unwrap();
        artifacts.files.insert(crate::cargo_path(&path, plain_path::canonical).unwrap(), (stamp(&path).unwrap(), producer));
    }

    artifacts.forget_rebuilt(&ws, &["b".into()]);

    for (root, kept) in [("a", true), ("c", true), ("b", false)] {
        assert_eq!(artifacts.files.contains_key(&crate::cargo_path(&dir.path().join(root), plain_path::canonical).unwrap()), kept, "root {root}");
    }
}
