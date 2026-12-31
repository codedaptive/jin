// codechi:test zut
use super::is_output_under;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[test]
fn is_output_under_keeps_a_tracked_file_under_either_top() {
    let tops = [Path::new("/link/w"), Path::new("/real/w")];
    let created = BTreeSet::from([PathBuf::from("/real/w/src"), PathBuf::from("/link/w/src")]);
    for (case, path, tracked, expected) in [
        ("tracked under the real top", "/real/w/src/a.rs", vec!["src/a.rs"], false),
        ("tracked under the given top", "/link/w/src/a.rs", vec!["src/a.rs"], false),
        ("untracked under the real top", "/real/w/src/b.rs", vec!["src/a.rs"], true),
        ("outside every created folder", "/real/w/lib/a.rs", vec![], false),
    ] {
        let tracked = tracked.iter().map(|t| t.to_string()).collect();
        assert_eq!(is_output_under(&tops, Path::new(path), &created, &tracked), expected, "{case}");
    }
}
