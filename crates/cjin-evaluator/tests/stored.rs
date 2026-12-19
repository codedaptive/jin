// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{Row, RowSource, ABSENT, DECL, ENV, LIST, OUT, PROGRAM, STAT, WT};

fn outside_folder() -> tempfile::TempDir {
    tempfile::Builder::new().prefix(".stored-outside-").tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap()
}

#[test]
fn declared_outside_rows_lists_every_declared_file_and_walks_folders() {
    let top = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let root = outside.path().canonicalize().unwrap();
    let folder = root.join("data");
    std::fs::create_dir_all(folder.join("nested/deeper")).unwrap();
    for file in [root.join("present.bin"), folder.join("a.bin"), folder.join("nested/deeper/b.bin")] {
        std::fs::write(file, "one").unwrap();
    }
    let paths = [root.join("present.bin"), root.join("missing.bin"), folder.clone()];
    let declared: Vec<_> = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    assert!(Evaluator::new(top.path()).declared_outside_rows().is_empty());
    let eval = Evaluator::new(top.path()).with_outside(&declared);
    let rows = eval.declared_outside_rows();
    let mut expected: Vec<_> = [
        root.join("present.bin"), root.join("missing.bin"), folder.clone(),
        folder.join("a.bin"), folder.join("nested/deeper/b.bin"),
    ].iter().map(|p| p.to_string_lossy().into_owned()).collect();
    expected.sort();
    assert_eq!(rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>(), expected);
    assert!(rows.iter().all(|r| r.kind == OUT));
    let missing = root.join("missing.bin").to_string_lossy().into_owned();
    assert_eq!(rows.iter().find(|r| r.name == missing).unwrap().hash, ABSENT);
    let present = root.join("present.bin").to_string_lossy().into_owned();
    let hash = &rows.iter().find(|r| r.name == present).unwrap().hash;
    assert_ne!(hash, ABSENT);
    assert!(!cjin_rows::is_unreadable(hash));
    let names = rows.iter().find(|r| r.name == folder.to_string_lossy()).unwrap();
    assert_eq!(eval.now(OUT, &names.name).hash, names.hash);
    assert_eq!(eval.current(names), names.hash);
}

#[cfg(unix)]
#[test]
fn a_symlink_inside_a_declared_folder_is_one_leaf() {
    let top = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let root = outside.path().canonicalize().unwrap();
    let folder = root.join("data");
    let target_dir = root.join("target-dir");
    let target_file = root.join("target.bin");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&target_dir).unwrap();
    std::fs::write(folder.join("real.bin"), "real").unwrap();
    std::fs::write(&target_file, "one").unwrap();
    std::fs::write(target_dir.join("t.bin"), "one").unwrap();
    std::os::unix::fs::symlink(&target_file, folder.join("file-link")).unwrap();
    std::os::unix::fs::symlink(&target_dir, folder.join("dir-link")).unwrap();
    let declared = [folder.to_string_lossy().into_owned()];
    let rows = Evaluator::new(top.path()).with_outside(&declared).declared_outside_rows();
    let names = rows.iter().find(|r| r.name == folder.to_string_lossy()).unwrap();
    assert_eq!(names.hash, "2eb132e68807c51d61a9ee69");
    assert_eq!(rows.iter().find(|r| r.name == folder.join("file-link").to_string_lossy()).unwrap().hash,
        "43dd47ea691c90a5fa7827892c70241913351963");
    assert!(!rows.iter().any(|r| r.name.ends_with("t.bin")));
    std::fs::write(target_dir.join("t.bin"), "a longer two").unwrap();
    std::fs::write(target_dir.join("added.bin"), "new").unwrap();
    let after = Evaluator::new(top.path()).with_outside(&declared).declared_outside_rows();
    assert_eq!(after.iter().find(|r| r.name == folder.to_string_lossy()).unwrap().hash, names.hash);
    assert!(!after.iter().any(|r| r.name.ends_with("added.bin") || r.name.ends_with("t.bin")));
    assert_eq!(rows.iter().find(|r| r.name == folder.join("dir-link").to_string_lossy()).unwrap().hash,
        cjin_rows::DIRECTORY);
}

#[test]
fn declared_outside_rows_reads_the_tree_now() {
    let top = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let file = outside.path().canonicalize().unwrap().join("m.bin");
    std::fs::write(&file, "one").unwrap();
    let name = file.to_string_lossy().into_owned();
    let eval = Evaluator::new(top.path()).with_outside(&[name.clone()]);
    let first = eval.now(OUT, &name);
    std::fs::write(&file, "a longer two").unwrap();
    let rows = eval.declared_outside_rows();
    let row = rows.iter().find(|r| r.name == name).unwrap();
    assert_ne!(row.hash, first.hash);
    assert_eq!(row.hash, "daa99c14650cb5b6a27c1e528743dcfc98e1fad7");
}

#[test]
fn a_file_covered_twice_is_one_row() {
    let top = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let root = outside.path().canonicalize().unwrap();
    let outer = root.join("outer");
    let inner = outer.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    let file = inner.join("f.bin");
    std::fs::write(&file, "one").unwrap();
    let declared: Vec<_> = [&outer, &inner, &file].iter().map(|p| p.to_string_lossy().into_owned()).collect();
    #[cfg(unix)]
    let declared = {
        let mut declared = declared;
        let link = root.join("outer-link");
        std::os::unix::fs::symlink(&outer, &link).unwrap();
        declared.push(link.to_string_lossy().into_owned());
        declared
    };
    let rows = Evaluator::new(top.path()).with_outside(&declared).declared_outside_rows();
    let expected: Vec<_> = [&outer, &inner, &file].iter().map(|p| p.to_string_lossy().into_owned()).collect();
    assert_eq!(rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>(), expected);
    assert!(rows.iter().all(|r| r.kind == OUT));
}

#[cfg(unix)]
#[test]
fn an_unreadable_path_under_a_declared_folder_is_unreadable() {
    use std::os::unix::fs::PermissionsExt;

    let top = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let folder = outside.path().canonicalize().unwrap().join("data");
    let locked = folder.join("locked");
    let secret = folder.join("secret.bin");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::write(locked.join("x.bin"), "one").unwrap();
    std::fs::write(&secret, "one").unwrap();
    let permissions: Vec<_> = [&locked, &secret].iter().map(|p| std::fs::metadata(p).unwrap().permissions()).collect();
    for path in [&locked, &secret] {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap();
    }
    let can_read = std::fs::read_dir(&locked).is_ok() || std::fs::read(&secret).is_ok();
    let rows = if can_read { Vec::new() } else {
        Evaluator::new(top.path()).with_outside(&[folder.to_string_lossy().into_owned()]).declared_outside_rows()
    };
    for (path, mode) in [&locked, &secret].iter().zip(permissions) {
        std::fs::set_permissions(path, mode).unwrap();
    }
    if can_read { return; }
    for path in [&locked, &secret] {
        let row = rows.iter().find(|r| r.name == path.to_string_lossy()).unwrap();
        assert!(cjin_rows::is_unreadable(&row.hash), "{row:?}");
    }
    assert!(rows.iter().all(|r| r.hash != ABSENT));
    assert!(!rows.iter().any(|r| r.name == locked.join("x.bin").to_string_lossy()));
}

#[test]
fn the_snapshot_sees_every_change_against_it() {
    use std::time::{Duration, SystemTime};

    for case in ["removed declaration", "same mtime edit", "deep addition", "nested removal", "unchanged"] {
        let top = tempfile::tempdir().unwrap();
        let outside = outside_folder();
        let root = outside.path().canonicalize().unwrap();
        let folder = root.join("data");
        let deeper = folder.join("nested/deeper");
        std::fs::create_dir_all(&deeper).unwrap();
        let file = if case == "removed declaration" || case == "same mtime edit" {
            root.join("declared.bin")
        } else {
            deeper.join("existing.bin")
        };
        std::fs::write(&file, "one").unwrap();
        let declared = if case == "removed declaration" || case == "same mtime edit" { &file } else { &folder };
        let eval = Evaluator::new(top.path()).with_outside(&[declared.to_string_lossy().into_owned()]);
        let snapshot = eval.declared_outside_rows();
        assert!(!snapshot.is_empty(), "{case}");
        let file_time = std::fs::metadata(&file).unwrap().modified().unwrap();
        let folder_time = std::fs::metadata(&folder).unwrap().modified().unwrap();
        let deeper_time = std::fs::metadata(&deeper).unwrap().modified().unwrap();
        match case {
            "removed declaration" | "nested removal" => std::fs::remove_file(&file).unwrap(),
            "same mtime edit" => {
                std::fs::write(&file, "two").unwrap();
                std::fs::File::options().write(true).open(&file).unwrap().set_modified(file_time).unwrap();
            }
            "deep addition" => std::fs::write(deeper.join("new.bin"), "new").unwrap(),
            "unchanged" => {}
            _ => unreachable!(),
        }
        std::fs::File::open(&deeper).unwrap().set_modified(deeper_time).unwrap();
        std::fs::File::open(&folder).unwrap().set_modified(folder_time).unwrap();
        let after = SystemTime::now() + Duration::from_secs(3600);
        let changed = eval.changed_since(&snapshot, after);
        eval.forget();
        let different = snapshot.iter().any(|r| eval.current(r) != r.hash);
        assert_eq!(changed.is_some(), case != "unchanged", "{case}: {changed:?}");
        assert_eq!(different, case != "unchanged", "{case}");
        if case == "deep addition" || case == "nested removal" {
            let names = snapshot.iter().find(|r| r.name == folder.to_string_lossy()).unwrap();
            assert_ne!(eval.current(names), names.hash, "{case}");
        }
    }
}

#[test]
fn rows_outside_the_code_keep_their_stored_hash() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("lib.py");
    std::fs::write(&file, "one").unwrap();
    std::fs::write(tmp.path().join("Cargo.lock"), "one").unwrap();
    let eval = Evaluator::new(tmp.path());
    let out = eval.now(OUT, &file.to_string_lossy());
    let lock = eval.now(WT, "Cargo.lock");
    assert_ne!(out.hash, "-");
    std::fs::write(&file, "a longer two").unwrap();
    std::fs::write(tmp.path().join("Cargo.lock"), "two").unwrap();
    eval.forget();
    for row in [
        out,
        lock,
        Row::new(PROGRAM, "/usr/bin/true", "old+x"),
        Row::new(DECL, "version:rustc -vV", "rustc 1.0"),
        Row::new(DECL, "python:py", "old environment"),
        Row::new(DECL, "platform", "another-platform"),
        Row::new(DECL, "isolation:a.py", "another isolation"),
    ] {
        assert_eq!(eval.current(&row), row.hash, "{row:?}");
    }
}

macro_rules! env_rows {
    ($( $test:ident: ($name:literal, $value:expr, $expected:literal, $current:literal) ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let tmp = tempfile::tempdir().unwrap();
                let eval = Evaluator::new(tmp.path());
                match $value {
                    Some(value) => std::env::set_var($name, value),
                    None => std::env::remove_var($name),
                }
                let actual = if $current {
                    eval.current(&Row::new(ENV, $name, "stale"))
                } else {
                    eval.now(ENV, $name).hash
                };
                std::env::remove_var($name);
                assert_eq!(actual, $expected);
            }
        )+
    };
}

env_rows! {
    env_now_abc: ("CJIN_ENV_INPUTS_NOW_A", Some("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", false),
    env_now_empty: ("CJIN_ENV_INPUTS_NOW_B", Some(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", false),
    env_now_unset: ("CJIN_ENV_INPUTS_NOW_C", None::<&str>, "unset", false),
    env_current_abc: ("CJIN_ENV_INPUTS_CURRENT_A", Some("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", true),
    env_current_empty: ("CJIN_ENV_INPUTS_CURRENT_B", Some(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", true),
    env_current_unset: ("CJIN_ENV_INPUTS_CURRENT_C", None::<&str>, "unset", true),
    env_current_session: ("TERM_PROGRAM_CJIN_ENV_INPUTS", Some("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", true),
    env_current_cargo_profile: ("CARGO_PROFILE_CJIN_ENV_INPUTS", Some("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", true),
}

#[test]
fn changed_since_names_every_traced_read_modified_after_the_start() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("src")).unwrap();
    std::fs::write(tmp.path().join("src/a.rs"), "one").unwrap();
    let outside = outside_folder();
    let file = outside.path().join("model.bin");
    std::fs::write(&file, "one").unwrap();
    let out = file.to_string_lossy().into_owned();
    let undeclared = outside.path().join("other.bin");
    std::fs::write(&undeclared, "one").unwrap();
    let undeclared = undeclared.to_string_lossy().into_owned();
    let created = outside.path().join("created.bin").to_string_lossy().into_owned();
    let missing = outside.path().join("missing.bin").to_string_lossy().into_owned();
    let removed = outside.path().join("removed.bin").to_string_lossy().into_owned();
    for name in ["removed-wt", "removed-stat"] {
        std::fs::write(tmp.path().join(name), "one").unwrap();
        std::fs::remove_file(tmp.path().join(name)).unwrap();
    }
    std::fs::create_dir(tmp.path().join("removed-list")).unwrap();
    std::fs::remove_dir(tmp.path().join("removed-list")).unwrap();
    std::fs::write(&removed, "one").unwrap();
    std::fs::remove_file(&removed).unwrap();
    let eval = Evaluator::new(tmp.path()).with_outside(&[out.clone(), created.clone(), missing.clone(), removed.clone()]);
    std::fs::write(&created, "made").unwrap();
    let before = std::time::SystemTime::UNIX_EPOCH;
    let after = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    let outside_hash = eval.now(OUT, &out).hash;
    let cases = [
        (WT, "src/a.rs", "", before, Some("src/a.rs")),
        (STAT, "src/a.rs", "", before, Some("src/a.rs")),
        (LIST, "src", "", before, Some("src")),
        (OUT, out.as_str(), "", before, Some(out.as_str())),
        (OUT, undeclared.as_str(), "", before, None),
        (OUT, created.as_str(), ABSENT, after, Some(created.as_str())),
        (OUT, missing.as_str(), ABSENT, before, None),
        (WT, "src/a.rs", "", after, None),
        (STAT, "src/a.rs", "", after, None),
        (LIST, "src", "", after, None),
        (OUT, out.as_str(), outside_hash.as_str(), after, None),
        (WT, "removed-wt", "blob-id", after, Some("removed-wt")),
        (STAT, "removed-stat", "f", after, Some("removed-stat")),
        (LIST, "removed-list", "entry", after, Some("removed-list")),
        (OUT, removed.as_str(), "blob-id", after, Some(removed.as_str())),
        (WT, "still-missing", ABSENT, before, None),
    ];
    for (kind, name, hash, started, expected) in cases {
        let rows = [Row::new(kind, name, hash)];
        assert_eq!(eval.changed_since(&rows, started).as_deref(), expected, "{kind} {name}");
    }
}

#[test]
fn changed_since_keeps_a_path_the_sparse_folder_leaves_out() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("sparse")).unwrap();
    std::fs::write(tmp.path().join("sparse/a.rs"), "one").unwrap();
    std::fs::remove_file(tmp.path().join("sparse/a.rs")).unwrap();
    std::fs::remove_dir(tmp.path().join("sparse")).unwrap();
    let left_out: std::collections::BTreeSet<String> = ["sparse/a.rs".to_string()].into_iter().collect();
    let visible = cjin_tree::CommitTree::from_paths(left_out.iter());
    let sparse = Evaluator::with_visible(tmp.path(), visible, &left_out).with_left_out(&left_out);
    let plain = Evaluator::new(tmp.path());
    let after = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    for (kind, name, hash) in [(WT, "sparse/a.rs", "blob-id"), (STAT, "sparse/a.rs", "f"), (LIST, "sparse", "entry")] {
        let rows = [Row::new(kind, name, hash)];
        assert_eq!(sparse.changed_since(&rows, after), None, "{kind} left out");
        assert_eq!(plain.changed_since(&rows, after).as_deref(), Some(name), "{kind} removed");
    }
}

#[cfg(unix)]
#[test]
fn an_unreadable_file_is_never_equal_between_calls_and_unchanged_within_a_run() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, SystemTime};

    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let out = outside.path().join("unreadable.bin");
    let wt = tmp.path().join("unreadable.rs");
    for file in [&out, &wt] {
        std::fs::write(file, "one").unwrap();
    }
    let out_name = out.to_string_lossy().into_owned();
    let eval = Evaluator::new(tmp.path()).with_outside(&[out_name.clone()]);
    let files = [(OUT, out_name.as_str(), &out), (WT, "unreadable.rs", &wt)];
    let metadata: Vec<_> = files.iter().map(|(_, _, file)| std::fs::metadata(file).unwrap()).collect();
    for (_, _, file) in &files {
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o000)).unwrap();
    }
    if files.iter().any(|(_, _, file)| std::fs::read(file).is_ok()) {
        for ((_, _, file), meta) in files.iter().zip(&metadata) {
            std::fs::set_permissions(file, meta.permissions()).unwrap();
        }
        return;
    }
    let after = SystemTime::now() + Duration::from_secs(3600);
    let mut observations = Vec::new();
    for ((kind, name, _), meta) in files.iter().zip(&metadata) {
        let modified = meta.modified().unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap();
        let legacy = format!("unreadable:{}:{}.{:09}", meta.len(), modified.as_secs(), modified.subsec_nanos());
        let first = eval.now(kind, name);
        eval.forget();
        let second = eval.now(kind, name);
        let mut comparisons = Vec::new();
        for hash in [legacy, "unreadable:1.000000001".to_string()] {
            eval.forget();
            let row = Row::new(*kind, *name, &hash);
            comparisons.push((eval.current(&row), hash));
        }
        let changed = eval.changed_since(std::slice::from_ref(&first), after);
        observations.push((first, second, comparisons, changed));
    }
    for ((_, _, file), meta) in files.iter().zip(&metadata) {
        std::fs::set_permissions(file, meta.permissions()).unwrap();
    }
    for (first, second, comparisons, changed) in observations {
        assert!(first.hash.starts_with("unreadable:"), "{first:?}");
        assert_ne!(first.hash, ABSENT);
        assert_eq!(first.hash, second.hash);
        for (current, stored) in comparisons {
            assert_ne!(current, stored);
        }
        assert_eq!(changed, None);
    }
}

#[cfg(unix)]
#[test]
fn a_path_that_becomes_unreadable_during_a_run_has_changed() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, SystemTime};

    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let file = outside.path().join("data.bin");
    std::fs::write(&file, "one").unwrap();
    let meta = std::fs::metadata(&file).unwrap();
    let handle = std::fs::File::options().write(true).open(&file).unwrap();
    let name = file.to_string_lossy().into_owned();
    let eval = Evaluator::new(tmp.path()).with_outside(&[name.clone()]);
    let readable = eval.now(OUT, &name);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&file).is_ok() {
        std::fs::set_permissions(&file, meta.permissions()).unwrap();
        return;
    }
    handle.set_modified(meta.modified().unwrap()).unwrap();
    let after = SystemTime::now() + Duration::from_secs(3600);
    eval.forget();
    let unreadable = eval.now(OUT, &name);
    let became_unreadable = eval.changed_since(&[readable], after);
    std::fs::set_permissions(&file, meta.permissions()).unwrap();
    handle.set_modified(meta.modified().unwrap()).unwrap();
    eval.forget();
    let became_readable = eval.changed_since(&[unreadable], after);
    assert_eq!(became_unreadable.as_deref(), Some(name.as_str()));
    assert_eq!(became_readable.as_deref(), Some(name.as_str()));

    std::fs::write(tmp.path().join("w.rs"), "one").unwrap();
    std::fs::write(tmp.path().join("control.rs"), "one").unwrap();
    std::fs::create_dir(tmp.path().join("d")).unwrap();
    std::fs::write(tmp.path().join("d/a.rs"), "one").unwrap();
    let mut results = Vec::new();
    for (kind, name, lock) in [(WT, "w.rs", true), (LIST, "d", true), (WT, "control.rs", false)] {
        let path = tmp.path().join(name);
        let meta = std::fs::metadata(&path).unwrap();
        let handle = std::fs::File::open(&path).unwrap();
        let eval = Evaluator::new(tmp.path());
        let row = eval.now(kind, name);
        if lock {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
            let can_read = if kind == LIST { std::fs::read_dir(&path).is_ok() } else { std::fs::read(&path).is_ok() };
            if can_read {
                std::fs::set_permissions(&path, meta.permissions()).unwrap();
                return;
            }
            if std::fs::metadata(&path).unwrap().modified().unwrap() != meta.modified().unwrap() {
                handle.set_modified(meta.modified().unwrap()).unwrap();
            }
        }
        eval.forget();
        let changed = eval.changed_since(&[row], after);
        if lock {
            std::fs::set_permissions(&path, meta.permissions()).unwrap();
        }
        results.push((name, changed));
    }
    assert_eq!(results, [
        ("w.rs", Some("w.rs".to_string())),
        ("d", Some("d".to_string())),
        ("control.rs", None),
    ]);
}

#[cfg(unix)]
#[test]
fn a_path_in_a_folder_jin_may_not_search_is_unreadable() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, SystemTime};

    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let locked = tmp.path().join("locked");
    let outside_locked = outside.path().join("locked");
    for folder in [&locked, &outside_locked] {
        std::fs::create_dir(folder).unwrap();
    }
    std::fs::write(locked.join("a.rs"), "one").unwrap();
    let out = outside_locked.join("f.bin");
    std::fs::write(&out, "one").unwrap();
    let permissions: Vec<_> = [&locked, &outside_locked].iter().map(|p| std::fs::metadata(p).unwrap().permissions()).collect();
    let name = out.to_string_lossy().into_owned();
    let eval = Evaluator::new(tmp.path()).with_outside(&[outside_locked.to_string_lossy().into_owned()]);
    for folder in [&locked, &outside_locked] {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o000)).unwrap();
    }
    if [&locked, &outside_locked].iter().any(|p| std::fs::read_dir(p).is_ok()) {
        for (folder, mode) in [&locked, &outside_locked].iter().zip(&permissions) {
            std::fs::set_permissions(folder, mode.clone()).unwrap();
        }
        return;
    }
    let after = SystemTime::now() + Duration::from_secs(3600);
    let mut observations = Vec::new();
    for (kind, path) in [(WT, "locked/a.rs"), (STAT, "locked/a.rs"), (LIST, "locked"), (OUT, name.as_str())] {
        let row = eval.now(kind, path);
        let changed = eval.changed_since(std::slice::from_ref(&row), after);
        observations.push((row, changed));
    }
    let recorded = Row::new(WT, "locked/a.rs", "blob-id");
    let became_unreadable = eval.changed_since(&[recorded], after);
    for (folder, mode) in [&locked, &outside_locked].iter().zip(&permissions) {
        std::fs::set_permissions(folder, mode.clone()).unwrap();
    }
    for (row, changed) in observations {
        assert!(row.hash.starts_with("unreadable:"), "{row:?}");
        assert_ne!(row.hash, ABSENT, "{row:?}");
        assert_eq!(changed, None, "{row:?}");
    }
    assert_eq!(became_unreadable.as_deref(), Some("locked/a.rs"));
}

#[test]
fn rows_from_reads_preserves_declared_outside_probes() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let canonical = outside.path().canonicalize().unwrap();
    let present = outside.path().join("present.bin");
    std::fs::write(&present, "one").unwrap();
    let declared_absent = outside.path().join("declared-absent.bin");
    let undeclared_absent = outside.path().join("undeclared-absent.bin");
    std::fs::create_dir(outside.path().join("real")).unwrap();
    let declared = vec![
        declared_absent.to_string_lossy().into_owned(),
        present.to_string_lossy().into_owned(),
    ];
    let cases = vec![
        (declared_absent, "declared-absent.bin", Some(false)),
        (undeclared_absent, "undeclared-absent.bin", None),
        (present, "present.bin", Some(true)),
    ];
    #[cfg(unix)]
    let (declared, cases) = {
        let (mut declared, mut cases) = (declared, cases);
        let linked_absent = outside.path().join("link/linked-absent.bin");
        std::os::unix::fs::symlink(outside.path().join("real"), outside.path().join("link")).unwrap();
        declared.push(linked_absent.to_string_lossy().into_owned());
        cases.push((linked_absent, "real/linked-absent.bin", Some(false)));
        (declared, cases)
    };
    let eval = Evaluator::new(tmp.path()).with_outside(&declared);
    for (path, name, expected) in cases {
        let reads = [path].into_iter().collect();
        let rows = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default()).rows;
        let canonical_name = canonical.join(name).to_string_lossy().into_owned();
        match expected {
            None => assert!(rows.is_empty(), "{name}: {rows:?}"),
            Some(false) => assert_eq!(rows, [Row::new(OUT, canonical_name, ABSENT)], "{name}"),
            Some(true) => {
                assert_eq!(rows.len(), 1, "{name}: {rows:?}");
                assert_eq!(rows[0].kind, OUT, "{name}");
                assert_eq!(rows[0].name, canonical_name, "{name}");
                assert_ne!(rows[0].hash, ABSENT, "{name}");
            }
        }
    }
}

#[test]
fn a_file_declared_outside_makes_a_result_stale() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let data = outside.path().join("data");
    std::fs::create_dir(&data).unwrap();
    let file = data.join("model.bin");
    std::fs::write(&file, "one").unwrap();
    let eval = Evaluator::new(tmp.path()).with_outside(&[data.to_string_lossy().into_owned()]);
    assert!(eval.declared_outside(&file));
    let other = outside.path().join("other");
    std::fs::write(&other, "x").unwrap();
    assert!(!eval.declared_outside(&other));
    let reads = [file.clone(), other].into_iter().collect();
    let read = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default());
    let names: Vec<_> = read.rows.iter().filter(|r| r.kind == OUT).map(|r| r.name.clone()).collect();
    assert_eq!(names, [file.canonicalize().unwrap().to_string_lossy().into_owned()]);
    let row = eval.now(OUT, &file.to_string_lossy());
    std::fs::write(&file, "a longer two").unwrap();
    eval.forget();
    assert_ne!(eval.current(&row), row.hash);
}

#[test]
fn an_edited_worktree_file_is_still_stale() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("a.rs"), "one").unwrap();
    let eval = Evaluator::new(tmp.path());
    let row = eval.now(WT, "a.rs");
    std::fs::write(tmp.path().join("a.rs"), "two").unwrap();
    eval.forget();
    assert_ne!(eval.current(&row), row.hash);
}

#[test]
fn a_declared_outside_file_is_compared_by_its_bytes() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let file = outside.path().join("model.bin");
    std::fs::write(&file, "one").unwrap();
    let when = std::fs::metadata(&file).unwrap().modified().unwrap();
    let eval = Evaluator::new(tmp.path()).with_outside(&[file.to_string_lossy().into_owned()]);
    let row = eval.now(OUT, &file.to_string_lossy());
    std::fs::write(&file, "two").unwrap();
    std::fs::File::options().write(true).open(&file).unwrap().set_modified(when).unwrap();
    eval.forget();
    assert_ne!(eval.current(&row), row.hash);
}

#[test]
fn a_declaration_wins_over_lock_toolchain_and_every_exclusion() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("target")).unwrap();
    for name in ["Cargo.lock", "rust-toolchain.toml", "target/model.bin"] {
        std::fs::write(top.join(name), "one").unwrap();
    }
    let declared = ["Cargo.lock", "rust-toolchain.toml", "target/model.bin"].map(String::from);
    let eval = Evaluator::new(&top).with_outside(&declared);
    let rows: Vec<Row> = declared.iter().map(|name| eval.now(WT, name)).collect();
    let reads = declared.iter().map(|name| top.join(name)).collect();
    let read = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default());
    assert_eq!(read.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Cargo.lock", "rust-toolchain.toml", "target/model.bin"]);
    assert!(read.untracked.is_empty());
    for name in &declared {
        std::fs::write(top.join(name), "two").unwrap();
    }
    eval.forget();
    for row in rows {
        assert_ne!(eval.current(&row), row.hash, "{row:?}");
    }
}

#[test]
fn a_declared_file_the_command_created_is_still_a_row() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::write(top.join("made.bin"), "made").unwrap();
    let declared = ["made.bin".to_string()];
    let created = [top.join("made.bin")].into();
    let reads = [top.join("made.bin")].into();
    let plain = Evaluator::new(&top);
    assert!(plain.rows_from_reads(&reads, &Default::default(), &Default::default(), &created).rows.is_empty());
    let eval = Evaluator::new(&top).with_outside(&declared);
    let read = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &created);
    assert_eq!(read.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["made.bin"]);
    assert!(read.outputs.is_empty());
}

/// The k9 review: `Package.resolved` pins outside packages and never makes a result stale, unless `jin.toml` declares
/// it under `outside`, when it is compared again.
#[test]
fn package_resolved_keeps_its_stored_hash_unless_declared_outside() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("pkg")).unwrap();
    std::fs::write(tmp.path().join("pkg/Package.resolved"), "one").unwrap();
    let row = Row::new(WT, "pkg/Package.resolved", "an older pin");
    assert_eq!(Evaluator::new(tmp.path()).current(&row), row.hash);
    let declared = Evaluator::new(tmp.path()).with_outside(&["pkg/Package.resolved".to_string()]);
    assert_ne!(declared.current(&row), row.hash, "a declared Package.resolved was not compared");
}
