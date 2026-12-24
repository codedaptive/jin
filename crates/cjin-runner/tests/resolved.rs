// codechi:test zit
use cjin_runner::resolved;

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
        ("existing file", file.clone(), file.canonicalize().unwrap()),
        ("root ancestor", missing.join("tail"), root.canonicalize().unwrap().join(missing.file_name().unwrap()).join("tail")),
    ];
    #[cfg(unix)]
    {
        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(&folder, &link).unwrap();
        cases.push(("symlink ancestor", link.join("missing/tail"), folder.canonicalize().unwrap().join("missing/tail")));
    }
    let mut failed = Vec::new();
    for (label, path, expected) in cases {
        if std::panic::catch_unwind(|| assert_eq!(resolved(&path), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
