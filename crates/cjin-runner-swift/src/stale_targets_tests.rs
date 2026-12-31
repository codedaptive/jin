use super::*;

#[test]
fn changes() {
    let mut old = Record::default();
    for name in ["A", "B", "C"] {
        old.targets.insert(name.into(), crate::Built { module: name.into(), ..Default::default() });
    }
    assert!(stale_targets(&old, &old).is_empty());
    let unreadable = Record { manifest: "unreadable:".into(), ..old.clone() };
    assert_eq!(stale_targets(&unreadable, &unreadable).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), vec!["A", "B", "C"]);
    let pins = Record { resolved: "unreadable:".into(), ..old.clone() };
    assert_eq!(stale_targets(&pins, &pins).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), vec!["A", "B", "C"]);
    let mut denied = old.clone();
    denied.targets.get_mut("A").unwrap().files.insert("wt:src/a.swift".into(), "unreadable:3:1.000000000".into());
    assert_eq!(stale_targets(&denied, &denied).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), vec!["A"]);
    for (manifest, resolved, want) in [("", "", vec!["A", "C"]), ("m", "", vec!["A", "B", "C"]), ("", "r", vec!["A", "B", "C"])] {
        let mut now = Record { manifest: manifest.into(), resolved: resolved.into(), ..old.clone() };
        now.targets.remove("C");
        now.targets.get_mut("A").unwrap().files.insert("wt:dep".into(), "x".into());
        assert_eq!(stale_targets(&old, &now).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), want);
    }
}
