// codechi:test zit
use read_regular::PathKind;

#[test]
fn resolved_keeps_missing_suffixes_after_canonicalizing_existing_ancestors() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    let file = folder.join("file");
    std::fs::write(&file, b"content").unwrap();
    let missing_error = |error: &std::io::Error| PathKind::from(error) == PathKind::Absent;
    let canonical_tmp = plain_path::canonical(tmp.path(), missing_error).unwrap();
    let root = canonical_tmp.ancestors().last().unwrap();
    let missing = root.join(tmp.path().file_name().unwrap());
    assert!(!missing.exists());
    let cases = vec![
        ("existing file", file.clone(), canonical_tmp.join("folder/file")),
        ("root ancestor", missing.join("tail"), root.join(missing.file_name().unwrap()).join("tail")),
    ];
    #[cfg(unix)]
    let cases = {
        let mut cases = cases;
        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(&folder, &link).unwrap();
        cases.push(("symlink ancestor", link.join("missing/tail"), canonical_tmp.join("folder/missing/tail")));
        let file_link = tmp.path().join("file-link");
        std::os::unix::fs::symlink(&file, &file_link).unwrap();
        cases.push(("final symlink is keyed as itself", file_link, canonical_tmp.join("file-link")));
        let inner = folder.join("inner");
        std::fs::create_dir(&inner).unwrap();
        let inner_link = tmp.path().join("inner-link");
        std::os::unix::fs::symlink(&inner, &inner_link).unwrap();
        cases.extend([
            ("symlink before parent", inner_link.join("../file"), canonical_tmp.join("folder/file")),
            ("missing suffix after symlink", inner_link.join("missing/../file"), canonical_tmp.join("folder/inner/missing/../file")),
            ("final parent resolves through link", inner_link.join(".."), canonical_tmp.join("folder")),
            ("final dot resolves through link", link.join("."), canonical_tmp.join("folder")),
            ("trailing separator resolves through link", link.join(""), canonical_tmp.join("folder")),
        ]);
        cases
    };
    let mut failed = Vec::new();
    for (label, path, expected) in cases {
        if std::panic::catch_unwind(|| assert_eq!(plain_path::key(&path, missing_error).unwrap(), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
