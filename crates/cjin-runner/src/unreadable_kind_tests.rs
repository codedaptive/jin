// codechi:test zut
mod unreadable_kind {
    use crate::unreadable_kind::unreadable_kind;
    use read_regular::PathKind;

    #[test]
    fn marks_path_kinds() {
        for (name, kind, expected) in [
            ("readable regular", PathKind::Regular { readable: true }, false),
            ("unreadable regular", PathKind::Regular { readable: false }, true),
            ("directory", PathKind::Directory, false),
            ("special", PathKind::Special, true),
            ("absent", PathKind::Absent, false),
            ("unreadable", PathKind::Unreadable, true),
        ] {
            assert_eq!(unreadable_kind(kind), expected, "{name}");
        }
    }
}
