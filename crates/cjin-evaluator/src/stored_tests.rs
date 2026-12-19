use crate::real_paths::RealPaths;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn declared_resolves_a_redirected_parent_after_clear() {
    let resolves = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&resolves);
    let probes = AtomicUsize::new(0);
    let real = RealPaths::new(
        move |path| match count.fetch_add(1, Ordering::SeqCst) {
            0 => Some(path.to_path_buf()),
            _ => Some(PathBuf::from("ext/src")),
        },
        move |path| Some(path.ends_with("link.rs") && probes.fetch_add(1, Ordering::SeqCst) > 0),
    );
    let outside = [PathBuf::from("ext")];
    let path = Path::new("top/src/file.rs");
    assert!(!super::declared(&outside, path, &real));
    assert_eq!(resolves.load(Ordering::SeqCst), 1);
    let link = Path::new("top/src/link.rs");
    assert!(!super::declared(&outside, link, &real));
    assert!(!super::declared(&outside, link, &real));
    real.clear();
    assert!(super::declared(&outside, path, &real));
    assert_eq!(resolves.load(Ordering::SeqCst), 2);
    assert_eq!(real.get(link), Some(PathBuf::from("ext/src")));
}

#[cfg(unix)]
#[test]
fn declared_checks_a_large_stored_set_without_a_realpath_per_row() {
    for (name, outside, path_kind, expected_true, expected_resolves, expected_links) in [
        ("empty", None, 0, 0, 0, Some(0)),
        ("lexical", Some("/ext"), 1, 5000, 0, None),
        ("parent cache", Some("/real/ext"), 0, 1000, 5, None),
        ("symlink cache", Some("/real/ext"), 2, 1000, 1, None),
        ("absent", Some("/real/ext"), 3, 0, 0, None),
    ] {
        let resolves = Arc::new(AtomicUsize::new(0));
        let links = Arc::new(AtomicUsize::new(0));
        let resolve_count = Arc::clone(&resolves);
        let link_count = Arc::clone(&links);
        let real = RealPaths::new(
            move |path: &Path| {
                resolve_count.fetch_add(1, Ordering::SeqCst);
                Some(match path.to_str().unwrap() {
                    "/top/src/d0" => PathBuf::from("/real/ext/d0"),
                    "/top/link.rs" => PathBuf::from("/real/ext/x.rs"),
                    _ => path.to_path_buf(),
                })
            },
            move |_path: &Path| {
                link_count.fetch_add(1, Ordering::SeqCst);
                match path_kind {
                    2 => Some(true),
                    3 => None,
                    _ => Some(false),
                }
            },
        );
        let outside: Vec<PathBuf> = outside.into_iter().map(PathBuf::from).collect();
        let mut true_count = 0;
        let folders = if path_kind < 2 { 5 } else { 1 };
        let files = if path_kind == 3 { 1 } else { 1000 };
        for folder in 0..folders {
            for file in 0..files {
                let path = match path_kind {
                    0 => PathBuf::from(format!("/top/src/d{folder}/f{file}.rs")),
                    1 => PathBuf::from(format!("/ext/d{folder}/f{file}.rs")),
                    2 => PathBuf::from("/top/link.rs"),
                    _ => PathBuf::from("/top/gone.rs"),
                };
                let answer = super::declared(&outside, &path, &real);
                let expected = match name {
                    "lexical" | "symlink cache" => true,
                    "parent cache" => folder == 0,
                    _ => false,
                };
                assert_eq!(answer, expected, "{name}: {}", path.display());
                true_count += usize::from(answer);
            }
        }
        assert_eq!(true_count, expected_true, "{name}: true answers");
        assert_eq!(resolves.load(Ordering::SeqCst), expected_resolves, "{name}: resolves");
        if let Some(expected) = expected_links {
            assert_eq!(links.load(Ordering::SeqCst), expected, "{name}: links");
        }
    }
}
