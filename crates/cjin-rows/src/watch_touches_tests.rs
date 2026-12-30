use crate::{watch_touches, Row, ENV, LIST, OUT, STAT, UNREADABLE_NAMES, WT};
use std::path::Path;

macro_rules! cases {
    ($( $name:ident: ($kind:expr, $row:expr, $hash:expr, $path:expr, $expected:expr) ),* $(,)?) => {
        $(#[test]
        fn $name() {
            let reads = [Row::new($kind, $row, $hash)];
            assert_eq!(watch_touches(Path::new("/repo"), Path::new($path), &reads), $expected);
        })*
    };
}

cases! {
    wt_exact: (WT, "src/a", "hash", "/repo/src/a", true),
    wt_other: (WT, "src/a", "hash", "/repo/src/b", false),
    wt_not_descendant: (WT, "src/a", "hash", "/repo/src/a/child", false),
    stat_exact: (STAT, "src/a", "f", "/repo/src/a", true),
    stat_sibling: (STAT, "src/a", "f", "/repo/src/b", false),
    list_child: (LIST, "src", "hash", "/repo/src/a", true),
    list_not_nested: (LIST, "src", "hash", "/repo/src/sub/a", false),
    list_not_self: (LIST, "src", "hash", "/repo/src", false),
    list_root_child: (LIST, ".", "hash", "/repo/a", true),
    list_root_not_nested: (LIST, ".", "hash", "/repo/sub/a", false),
    outside_file: (OUT, "/outside/a", "file", "/outside/a", true),
    outside_file_not_child: (OUT, "/outside/a", "file", "/outside/a/child", false),
    outside_folder: (OUT, "/outside/a", "names:abc", "/outside/a", true),
    outside_folder_child: (OUT, "/outside/a", "names:abc", "/outside/a/sub/file", true),
    outside_unreadable_child: (OUT, "/outside/a", UNREADABLE_NAMES, "/outside/a/child", true),
    outside_component_boundary: (OUT, "/outside/a", "names:abc", "/outside/ab/child", false),
    unrelated_kind: (ENV, "/repo/src/a", "hash", "/repo/src/a", false),
}
