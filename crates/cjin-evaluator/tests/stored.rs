// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{Row, RowSource, ABSENT, DECL, ENV, LIST, OUT, PROGRAM, STAT, WT};

fn outside_folder() -> tempfile::TempDir {
    tempfile::Builder::new().prefix(".stored-outside-").tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap()
}

#[test]
fn rows_outside_the_code_keep_their_stored_hash() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("lib.py");
    std::fs::write(&file, "one").unwrap();
    std::fs::write(tmp.path().join("Cargo.lock"), "one").unwrap();
    let tracked = std::collections::BTreeSet::from(["Cargo.lock".to_string()]);
    let eval = Evaluator::with_visible(tmp.path(), cjin_tree::CommitTree::from_paths(tracked.iter()), &tracked);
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
    let eval = Evaluator::new(tmp.path()).with_outside(&[out.clone(), created.clone(), missing.clone(), removed.clone()], None);
    std::fs::write(&created, "made").unwrap();
    let before = std::time::SystemTime::UNIX_EPOCH;
    let after = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    let wt = eval.now(WT, "src/a.rs").hash;
    let stat = eval.now(STAT, "src/a.rs").hash;
    let list = eval.now(LIST, "src").hash;
    let outside_hash = eval.now(OUT, &out).hash;
    let cases = [
        (WT, "src/a.rs", "", before, Some("src/a.rs")),
        (STAT, "src/a.rs", "", before, Some("src/a.rs")),
        (LIST, "src", "", before, Some("src")),
        (OUT, out.as_str(), "", before, Some(out.as_str())),
        (OUT, undeclared.as_str(), "", before, None),
        (OUT, created.as_str(), ABSENT, after, Some(created.as_str())),
        (OUT, missing.as_str(), ABSENT, before, None),
        (OUT, missing.as_str(), ABSENT, after, None),
        (WT, "still-missing", ABSENT, before, None),
        (WT, "src/a.rs", wt.as_str(), after, None),
        (STAT, "src/a.rs", stat.as_str(), after, None),
        (LIST, "src", list.as_str(), after, None),
        (OUT, out.as_str(), outside_hash.as_str(), after, None),
        (WT, "removed-wt", "blob-id", after, Some("removed-wt")),
        (STAT, "removed-stat", "f", after, Some("removed-stat")),
        (LIST, "removed-list", "entry", after, Some("removed-list")),
        (OUT, removed.as_str(), "blob-id", after, Some(removed.as_str())),
        (WT, "still-missing", ABSENT, after, None),
    ];
    for (kind, name, hash, started, expected) in cases {
        let rows = [Row::new(kind, name, hash)];
        assert_eq!(eval.changed_since(&rows, started, Some(&Default::default())).as_deref(), expected, "{kind} {name}");
    }
}

#[cfg(windows)]
#[test]
fn changed_since_without_change_time_reads_the_bytes_and_the_write_time() {
    use std::time::{Duration, UNIX_EPOCH};

    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("src")).unwrap();
    let names = ["src/old.rs", "src/restored.rs", "src/different.rs", "src/margin.rs"];
    for name in names {
        std::fs::write(tmp.path().join(name), "one").unwrap();
    }
    let eval = Evaluator::new(tmp.path());
    let rows = names.map(|name| eval.now(WT, name));
    let started = UNIX_EPOCH + Duration::from_millis(2_000_000_000_500);
    let old = started - Duration::from_secs(1000);
    std::fs::write(tmp.path().join(names[1]), "two").unwrap();
    std::fs::write(tmp.path().join(names[1]), "one").unwrap();
    std::fs::write(tmp.path().join(names[2]), "two").unwrap();
    for (name, modified) in [
        (names[0], old),
        (names[1], started + Duration::from_secs(1)),
        (names[2], old),
        (names[3], started - Duration::from_millis(50)),
    ] {
        std::fs::File::options().write(true).open(tmp.path().join(name)).unwrap().set_modified(modified).unwrap();
    }
    for (row, expected) in rows.iter().zip([None, Some(names[1]), Some(names[2]), Some(names[3])]) {
        assert_eq!(eval.changed_since(std::slice::from_ref(row), started, None).as_deref(), expected, "{}", row.name);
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
        assert_eq!(sparse.changed_since(&rows, after, None), None, "{kind} left out");
        assert_eq!(plain.changed_since(&rows, after, None).as_deref(), Some(name), "{kind} removed");
    }
}

#[cfg(unix)]
#[test]
fn changed_since_names_a_file_whose_mtime_was_set_back_during_the_run() {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("src")).unwrap();
    std::fs::write(tmp.path().join("src/back.rs"), "one").unwrap();
    let eval = Evaluator::new(tmp.path());
    let started = SystemTime::now();
    std::fs::File::options()
        .write(true)
        .open(tmp.path().join("src/back.rs"))
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000))
        .unwrap();
    assert_eq!(eval.changed_since(&[Row::new(WT, "src/back.rs", "")], started, None).as_deref(), Some("src/back.rs"));
}

#[cfg(unix)]
#[test]
fn an_unreadable_declared_outside_file_remains_present() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let file = outside.path().join("unreadable.bin");
    std::fs::write(&file, "one").unwrap();
    let permissions = std::fs::metadata(&file).unwrap().permissions();
    let eval = Evaluator::new(tmp.path()).with_outside(&[file.to_string_lossy().into_owned()], None);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    let unreadable = std::fs::read(&file).is_err();
    let after = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    let row = eval.now(OUT, &file.to_string_lossy());
    eval.forget();
    let first = eval.current(&row);
    eval.forget();
    let second = eval.current(&row);
    let changed = eval.changed_since(std::slice::from_ref(&row), after, None);
    std::fs::set_permissions(&file, permissions).unwrap();
    assert!(unreadable, "file must be unreadable");
    assert_ne!(row.hash, ABSENT);
    assert!(row.hash.starts_with(cjin_rows::UNREADABLE));
    assert_eq!(first, row.hash);
    assert_eq!(second, row.hash);
    assert_eq!(changed, None);
}

#[cfg(unix)]
#[test]
fn unsearchable_paths_are_unreadable_and_named_once_readable_again() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let locked = tmp.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::write(locked.join("a.rs"), "one").unwrap();
    let permissions = std::fs::metadata(&locked).unwrap().permissions();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let unsearchable = std::fs::metadata(locked.join("a.rs")).is_err();
    let eval = Evaluator::new(tmp.path());
    let after = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    let cases: Vec<_> = [(WT, "locked/a.rs"), (STAT, "locked/a.rs"), (LIST, "locked")]
        .into_iter()
        .map(|(kind, name)| {
            let row = eval.now(kind, name);
            let changed = eval.changed_since(std::slice::from_ref(&row), after, None);
            (kind, row, changed)
        })
        .collect();
    let filtered = eval.current(&Row::new(LIST, "locked", "x/out.bin"));
    std::fs::set_permissions(&locked, permissions).unwrap();
    assert!(unsearchable, "locked folder must be unsearchable");
    assert!(filtered.starts_with(cjin_rows::UNREADABLE), "filtered LIST: {filtered:?}");
    for (kind, row, changed) in cases {
        assert!(row.hash.starts_with(cjin_rows::UNREADABLE), "{kind}: {:?}", row.hash);
        assert_eq!(changed.as_deref(), (kind == LIST).then_some("locked"), "{kind}");
        let readable = eval.changed_since(std::slice::from_ref(&row), after, None);
        assert_eq!(readable.as_deref(), Some(row.name.as_str()), "{kind} readable again");
    }
}

#[cfg(unix)]
#[test]
fn a_path_that_becomes_unreadable_during_a_run_has_changed() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let open = tmp.path().join("open");
    let plain = tmp.path().join("plain.rs");
    std::fs::create_dir(&open).unwrap();
    std::fs::write(open.join("b.rs"), "one").unwrap();
    std::fs::write(&plain, "one").unwrap();
    let eval = Evaluator::new(tmp.path());
    let rows = [eval.now(WT, "open/b.rs"), eval.now(LIST, "open"), eval.now(WT, "plain.rs"), Row::new(WT, "open/missing.rs", ABSENT)];
    let folder = std::fs::metadata(&open).unwrap().permissions();
    let file = std::fs::metadata(&plain).unwrap().permissions();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o000)).unwrap();
    std::fs::set_permissions(&plain, std::fs::Permissions::from_mode(0o000)).unwrap();
    let denied = std::fs::metadata(open.join("b.rs")).is_err() && std::fs::read(&plain).is_err();
    let after = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    let changed: Vec<_> = rows.iter().map(|row| (row.name.clone(), eval.changed_since(std::slice::from_ref(row), after, None))).collect();
    std::fs::set_permissions(&open, folder).unwrap();
    std::fs::set_permissions(&plain, file).unwrap();
    assert!(denied, "open folder and plain.rs must be unreadable");
    for (name, changed) in changed {
        assert_eq!(changed.as_deref(), Some(name.as_str()), "{name}");
    }
}

#[test]
fn rows_from_reads_preserves_declared_outside_probes() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let present = outside.path().join("present.bin");
    std::fs::write(&present, "one").unwrap();
    let declared_absent = outside.path().join("declared-absent.bin");
    let undeclared_absent = outside.path().join("undeclared-absent.bin");
    std::fs::create_dir(outside.path().join("real")).unwrap();
    let linked_absent = outside.path().join("link/linked-absent.bin");
    let mut declared = vec![
        declared_absent.to_string_lossy().into_owned(),
        present.to_string_lossy().into_owned(),
    ];
    let mut cases = vec![
        (declared_absent, "declared-absent.bin", Some(false)),
        (undeclared_absent, "undeclared-absent.bin", None),
        (present, "present.bin", Some(true)),
    ];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(outside.path().join("real"), outside.path().join("link")).unwrap();
        declared.push(linked_absent.to_string_lossy().into_owned());
        cases.push((linked_absent, "link/linked-absent.bin", Some(false)));
    }
    let eval = Evaluator::new(tmp.path()).with_outside(&declared, None);
    for (path, name, expected) in cases {
        let reads = [path].into_iter().collect();
        let rows = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &Default::default()).rows;
        let declared_name = outside.path().join(name).to_string_lossy().into_owned();
        match expected {
            None => assert!(rows.is_empty(), "{name}: {rows:?}"),
            Some(false) => assert_eq!(rows, [Row::new(OUT, declared_name, ABSENT)], "{name}"),
            Some(true) => {
                assert_eq!(rows.len(), 1, "{name}: {rows:?}");
                assert_eq!(rows[0].kind, OUT, "{name}");
                assert_eq!(rows[0].name, declared_name, "{name}");
                assert_ne!(rows[0].hash, ABSENT, "{name}");
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn rows_from_reads_names_a_declared_link_folder_and_its_members() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let root = outside.path().canonicalize().unwrap();
    let real = root.join("real");
    let link = root.join("link");
    std::fs::create_dir(&real).unwrap();
    std::fs::write(real.join("f"), "data").unwrap();
    symlink(&real, &link).unwrap();
    let name = link.to_string_lossy().into_owned();
    let member = link.join("f").to_string_lossy().into_owned();
    let eval = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let reads = [real.join("f")].into();
    let rows = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &Default::default()).rows;
    let outside_rows: Vec<_> = rows.iter().filter(|row| row.kind == OUT).collect();
    let folders: Vec<_> = outside_rows.iter().filter(|row| row.name == name).collect();
    assert_eq!(folders.len(), 1, "declared folder: {outside_rows:?}");
    assert!(folders[0].hash.starts_with("names:"), "{:?}", folders[0]);
    assert!(outside_rows.iter().all(|row| row.name == name || row.name == member), "{outside_rows:?}");
}

#[cfg(unix)]
#[test]
fn rows_from_reads_names_a_folder_under_a_link_and_its_member() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let root = outside.path().canonicalize().unwrap();
    let real = root.join("real");
    let link = root.join("link");
    std::fs::create_dir_all(real.join("sub")).unwrap();
    std::fs::write(real.join("sub/f"), "data").unwrap();
    symlink(&real, &link).unwrap();
    let name = link.join("sub").to_string_lossy().into_owned();
    let member = link.join("sub/f").to_string_lossy().into_owned();
    let eval = Evaluator::new(&top).with_outside(&[name.clone()], None);
    let reads = [real.join("sub/f")].into();
    let rows = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &Default::default()).rows;
    let outside_rows: Vec<_> = rows.iter().filter(|row| row.kind == OUT).collect();
    let folders: Vec<_> = outside_rows.iter().filter(|row| row.name == name).collect();
    assert_eq!(folders.len(), 1, "declared folder: {outside_rows:?}");
    assert!(folders[0].hash.starts_with("names:"), "{:?}", folders[0]);
    assert!(outside_rows.iter().any(|row| row.name == member), "{outside_rows:?}");
    assert!(outside_rows.iter().all(|row| row.name == name || row.name == member), "{outside_rows:?}");
}

#[test]
fn a_file_declared_outside_makes_a_result_stale() {
    let tmp = tempfile::tempdir().unwrap();
    let outside = outside_folder();
    let data = outside.path().join("data");
    std::fs::create_dir(&data).unwrap();
    let file = data.join("model.bin");
    std::fs::write(&file, "one").unwrap();
    let eval = Evaluator::new(tmp.path()).with_outside(&[data.to_string_lossy().into_owned()], None);
    assert!(eval.declared_outside(&file));
    let other = outside.path().join("other");
    std::fs::write(&other, "x").unwrap();
    assert!(!eval.declared_outside(&other));
    let reads = [file.clone(), other].into_iter().collect();
    let read = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &Default::default());
    let names: Vec<_> = read.rows.iter().filter(|r| r.kind == OUT).map(|r| r.name.clone()).collect();
    assert_eq!(names, [
        data.to_string_lossy().into_owned(),
        file.to_string_lossy().into_owned(),
    ]);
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
    let eval = Evaluator::new(tmp.path()).with_outside(&[file.to_string_lossy().into_owned()], None);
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
    let eval = Evaluator::new(&top).with_outside(&declared, None);
    let rows: Vec<Row> = declared.iter().map(|name| eval.now(WT, name)).collect();
    let reads = declared.iter().map(|name| top.join(name)).collect();
    let read = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &Default::default());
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
    assert!(plain.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &created).rows.is_empty());
    let eval = Evaluator::new(&top).with_outside(&declared, None);
    let read = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &Default::default(), &created);
    assert_eq!(read.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["made.bin"]);
    assert!(read.outputs.is_empty());
}

#[test]
fn package_resolved_keeps_its_stored_hash_only_when_tracked_and_not_declared_outside() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("pkg")).unwrap();
    std::fs::write(tmp.path().join("pkg/Package.resolved"), "one").unwrap();
    let row = Row::new(WT, "pkg/Package.resolved", "an older pin");
    let tracked = std::collections::BTreeSet::from(["pkg/Package.resolved".to_string()]);
    let kept = Evaluator::with_visible(tmp.path(), cjin_tree::CommitTree::from_paths(tracked.iter()), &tracked);
    let untracked = Evaluator::new(tmp.path());
    let declared = Evaluator::with_visible(tmp.path(), cjin_tree::CommitTree::from_paths(tracked.iter()), &tracked)
        .with_outside(&["pkg/Package.resolved".to_string()], None);
    let cases = [("tracked", kept, true), ("declared outside", declared, false), ("untracked", untracked, false)];
    for (name, eval, equal) in cases {
        if equal {
            assert_eq!(eval.current(&row), row.hash, "{name}");
        } else {
            assert_ne!(eval.current(&row), row.hash, "{name}");
        }
    }
}
