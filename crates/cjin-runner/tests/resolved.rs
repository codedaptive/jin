// codechi:test zit
use cjin_runner::{canonical, resolved};
use std::path::{Path, PathBuf};

fn plain(path: &Path) -> PathBuf {
    let text = path.to_str().unwrap();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text))
}

#[test]
fn resolved_keeps_missing_suffixes_after_canonicalizing_existing_ancestors() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    let file = folder.join("file");
    std::fs::write(&file, b"content").unwrap();
    let canonical_tmp = tmp.path().canonicalize().unwrap();
    let root = canonical_tmp.ancestors().last().unwrap();
    let missing = root.join(tmp.path().file_name().unwrap());
    assert!(!missing.exists());
    let mut cases = vec![
        ("existing file", file.clone(), plain(&file.canonicalize().unwrap())),
        ("root ancestor", missing.join("tail"), plain(&root.canonicalize().unwrap().join(missing.file_name().unwrap()).join("tail"))),
        ("verbatim missing", PathBuf::from(r"\\?\C:\jin-absent-7f3a\tail"), PathBuf::from(r"C:\jin-absent-7f3a\tail")),
    ];
    #[cfg(unix)]
    {
        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(&folder, &link).unwrap();
        cases.push(("symlink ancestor", link.join("missing/tail"), plain(&folder.canonicalize().unwrap().join("missing/tail"))));
    }
    let mut failed = Vec::new();
    for (label, path, expected) in cases {
        if std::panic::catch_unwind(|| assert_eq!(resolved(&path), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn canonical_returns_plain_existing_paths_and_errors_for_missing_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("file");
    std::fs::write(&file, b"content").unwrap();
    let cases = [
        ("existing file", file.clone(), Some(plain(&file.canonicalize().unwrap()))),
        ("missing file", tmp.path().join("missing"), None),
    ];
    let mut failed = Vec::new();
    for (label, path, expected) in cases {
        if std::panic::catch_unwind(|| assert_eq!(canonical(&path).ok(), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
