use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[test]
fn commit_keeps_unresolved_change_sides_out_of_reads() {
    let cases = [
        ("remove", Change::Remove { path: "/partial/gone".into(), unresolved: true },
            vec!["/partial/gone"], vec![], vec!["/partial/gone"], vec![], vec![]),
        ("resolved remove", Change::Remove { path: "/resolved/gone".into(), unresolved: false },
            vec!["/resolved/gone"], vec![], vec![], vec![], vec![]),
        ("rename source", Change::Rename {
            from: "/partial/from".into(), to: "/resolved/to".into(),
            unresolved_from: true, unresolved_to: false, effect: RenameEffect::Ordinary,
        }, vec![], vec![("/resolved/to", "/partial/from")], vec![], vec!["/partial/from"], vec![]),
        ("rename destination", Change::Rename {
            from: "/resolved/from".into(), to: "/partial/to".into(),
            unresolved_from: false, unresolved_to: true, effect: RenameEffect::Ordinary,
        }, vec![], vec![("/partial/to", "/resolved/from")], vec![], vec![], vec!["/partial/to"]),
        ("exchange source", Change::Rename {
            from: "/partial/from".into(), to: "/resolved/to".into(),
            unresolved_from: true, unresolved_to: false, effect: RenameEffect::Exchange,
        }, vec![], vec![("/resolved/to", "/partial/from"), ("/partial/from", "/resolved/to")],
            vec![], vec!["/partial/from"], vec!["/partial/from"]),
        ("exchange destination", Change::Rename {
            from: "/resolved/from".into(), to: "/partial/to".into(),
            unresolved_from: false, unresolved_to: true, effect: RenameEffect::Exchange,
        }, vec![], vec![("/partial/to", "/resolved/from"), ("/resolved/from", "/partial/to")],
            vec![], vec!["/partial/to"], vec!["/partial/to"]),
    ];
    for (name, change, removed, renamed, unresolved_removed, unresolved_from, unresolved_to) in cases {
        let mut tracer = Tracer {
            root: 17,
            named_reads: false,
            groups: [(17, 17)].into(),
            processes: Default::default(),
            pending: Default::default(),
            tracees: Default::default(),
            read: Default::default(),
            kinds: Default::default(),
            unresolved: Default::default(),
            unseen: Vec::new(),
            root_end: None,
        };
        tracer.commit(17, change);
        let process = &tracer.processes[&17];
        assert_eq!(process.removed, removed.into_iter().map(PathBuf::from).collect::<BTreeSet<_>>(), "{name}");
        assert_eq!(process.renamed, renamed.into_iter().map(|(to, from)| (PathBuf::from(to), PathBuf::from(from)))
            .collect::<BTreeMap<_, _>>(), "{name}");
        assert_eq!(process.unresolved_removed, unresolved_removed.into_iter().map(PathBuf::from).collect::<BTreeSet<_>>(), "{name}");
        assert_eq!(process.unresolved_rename_from, unresolved_from.into_iter().map(PathBuf::from).collect::<BTreeSet<_>>(), "{name}");
        assert_eq!(process.unresolved_rename_to, unresolved_to.into_iter().map(PathBuf::from).collect::<BTreeSet<_>>(), "{name}");
        assert!(process.paths.is_empty(), "{name}");
        assert!(process.unresolved.is_empty(), "{name}");
        assert!(tracer.read.is_empty(), "{name}");
        assert!(tracer.kinds.is_empty(), "{name}");
        assert!(tracer.unresolved.is_empty(), "{name}");
    }
}

#[test]
fn commit_keeps_a_whiteout_source_unresolved_as_the_made_name() {
    let mut tracer = Tracer {
        root: 17,
        named_reads: false,
        groups: [(17, 17)].into(),
        processes: Default::default(),
        pending: Default::default(),
        tracees: Default::default(),
        read: Default::default(),
        kinds: Default::default(),
        unresolved: Default::default(),
        unseen: Vec::new(),
        root_end: None,
    };
    tracer.commit(17, Change::Rename {
        from: "/partial/from".into(), to: "/resolved/to".into(),
        unresolved_from: true, unresolved_to: false, effect: RenameEffect::Whiteout,
    });
    let from = PathBuf::from("/partial/from");
    let made = BTreeMap::from([(from.clone(), ReadKind::Create)]);
    let unresolved = BTreeSet::from([from.clone()]);
    let process = &tracer.processes[&17];
    assert_eq!(process.paths, made);
    assert_eq!(tracer.kinds, made);
    assert_eq!(process.unresolved, unresolved);
    assert_eq!(tracer.unresolved, unresolved);
    assert_eq!(process.unresolved_rename_from, unresolved);
    assert!(process.unresolved_rename_to.is_empty());
    assert_eq!(process.renamed, BTreeMap::from([(PathBuf::from("/resolved/to"), from)]));
}
