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
        Row::new(ENV, "RUSTFLAGS", "an older flag"),
    ] {
        assert_eq!(eval.current(&row), row.hash, "{row:?}");
    }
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
    let eval = Evaluator::new(tmp.path()).with_outside(&[out.clone(), created.clone(), missing.clone()]);
    std::fs::write(&created, "made").unwrap();
    let before = std::time::SystemTime::UNIX_EPOCH;
    let after = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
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
        (OUT, out.as_str(), "", after, None),
    ];
    for (kind, name, hash, started, expected) in cases {
        let rows = [Row::new(kind, name, hash)];
        assert_eq!(eval.changed_since(&rows, started).as_deref(), expected, "{kind} {name}");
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
