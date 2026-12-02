use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::repo_relative;

#[test]
fn repo_relative_maps_reads_under_the_canonical_root() {
    let existing: BTreeSet<PathBuf> = [
        "/var/x",
        "/var/x/repo",
        "/var/x/repo/src",
        "/var/x/repo/src/a.rs",
        "/var/x/repo/data.txt",
        "/private/var/x/repo/fixtures",
        "/private/var/x/repo/fixtures/d.txt",
        "/var/x/repo/gone",
        "/usr/lib",
        "/usr/lib/libc.dylib",
        "/var/x/repo2",
        "/var/x/repo2/a.txt",
    ].into_iter().map(PathBuf::from).collect();
    let canonical = |path: &Path| {
        if path == Path::new("/var/x/repo/link.txt") {
            return Some(PathBuf::from("/private/var/x/repo/data.txt"));
        }
        existing.contains(path).then(|| {
            path.strip_prefix("/var")
                .map(|rest| Path::new("/private/var").join(rest))
                .unwrap_or_else(|_| path.to_path_buf())
        })
    };
    for (read, expected) in [
        ("/var/x/repo/src/a.rs", Some("src/a.rs")),
        ("/var/x/repo/link.txt", Some("link.txt")),
        ("/private/var/x/repo/fixtures/d.txt", Some("fixtures/d.txt")),
        ("/var/x/repo/gone/new.txt", Some("gone/new.txt")),
        ("/usr/lib/libc.dylib", None),
        ("/var/x/repo", None),
        ("/var/x/repo2/a.txt", None),
    ] {
        let result = repo_relative(&BTreeSet::from([PathBuf::from(read)]), Path::new("/var/x/repo"), &canonical);
        let expected: BTreeSet<String> = expected.into_iter().map(str::to_owned).collect();
        assert_eq!(result, expected, "{read}");
    }
}
