use super::*;

#[test]
fn changes() {
    let mut old = Record::default();
    for name in ["A", "B", "C"] {
        old.targets.insert(name.into(), crate::Built { module: name.into(), ..Default::default() });
    }
    assert!(stale_targets(&old, &old).is_empty());
    for (manifest, resolved, want) in [("", "", vec!["A", "C"]), ("m", "", vec!["A", "B", "C"]), ("", "r", vec!["A", "B", "C"])] {
        let mut now = Record { manifest: manifest.into(), resolved: resolved.into(), ..old.clone() };
        now.targets.remove("C");
        now.targets.get_mut("A").unwrap().files.insert("wt:dep".into(), "x".into());
        assert_eq!(stale_targets(&old, &now).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), want);
    }
}
