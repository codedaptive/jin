use super::scratch_repo::{Scratch, CHECK};

#[test]
fn cover_of_matches_files_and_folders() {
    let repo = Scratch::repo();
    repo.write("jin.toml", &format!("{CHECK}covers = [\"src/*.rs\", \"gen?\"]\n"));
    for path in [
        "src/a.rs", "src/b.txt", "src/sub/b.rs", "gen1/x.txt", "gen1/deep/y.txt", "gen22/z.txt", "README",
    ] {
        repo.write(path, "content\n");
    }
    repo.commit("fixture");
    let checked = checks::read_checks(
        &[checks::CheckFile {
            path: "jin.toml".into(),
            text: std::fs::read_to_string(repo.0.join("jin.toml")).unwrap(),
        }],
        &|path| repo.0.join(path).is_file(),
    );
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
    let check = &checked.checks[0];
    let covered = runners::cover::read_covered_code(check, &repo.0).unwrap();
    let package = crate::proof::package_paths_at(&runners::EntriesReader::at(&repo.0, &covered.entries), check).unwrap();
    let paths: Vec<_> = crate::proof::cover_refs_with(check, package.as_deref(), &covered.entries)
        .into_iter()
        .map(|entry| entry.path.as_str())
        .collect();
    assert_eq!(paths, ["gen1/deep/y.txt", "gen1/x.txt", "src/a.rs"]);
}

#[test]
fn cover_refs_with_takes_a_package_read_from_the_folder_when_its_manifest_entry_holds_only_its_id() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"pa\"\nkind = \"test\"\nrunner = \"cargo\"\nrun = \"cargo test -p pa\"\ncovers = \"package\"\npackage = \"pa\"\n");
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    repo.write("Cargo.lock", "lock\n");
    repo.write("README.md", "readme\n");
    repo.write("crates/a/Cargo.toml", "[package]\nname = \"pa\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\npb = { path = \"../b\" }\n");
    repo.write("crates/b/Cargo.toml", "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    repo.write("crates/c/Cargo.toml", "[package]\nname = \"pc\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    for path in ["crates/a/src/lib.rs", "crates/b/src/lib.rs", "crates/c/src/lib.rs"] {
        repo.write(path, "pub fn example() {}\n");
    }
    repo.commit("fixture");
    let checked = checks::read_checks(
        &[checks::CheckFile {
            path: "jin.toml".into(),
            text: std::fs::read_to_string(repo.0.join("jin.toml")).unwrap(),
        }],
        &|path| repo.0.join(path).is_file(),
    );
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
    let check = &checked.checks[0];
    let none = checks::Check {
        cover: checks::Cover::Paths(Vec::new()),
        starts: None,
        also: Vec::new(),
        runner: None,
        results: None,
        ..check.clone()
    };
    let folder = runners::read_folder(&repo.0).unwrap();
    let mut entries = runners::covered_code_in(&folder, &none).unwrap().entries;
    let mut manifests = 0;
    for entry in &mut entries {
        if entry.path == "Cargo.toml" || entry.path.ends_with("/Cargo.toml") {
            match &mut entry.content {
                receipts::EntryContent::File { bytes, id, .. } => {
                    assert!(id.is_some(), "{} has no git id", entry.path);
                    bytes.clear();
                    manifests += 1;
                }
                other => panic!("{} is not a file: {other:?}", entry.path),
            }
        }
    }
    assert_eq!(manifests, 4);
    let rows = [
        ("with repository top", runners::EntriesReader::at(&repo.0, &entries), Ok(vec![
            "Cargo.lock", "Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs",
            "crates/b/Cargo.toml", "crates/b/src/lib.rs",
        ])),
        ("without repository top", runners::EntriesReader::new(&entries), Err("holds only its git id")),
    ];
    let mut failures = Vec::new();
    for (name, reader, expected) in rows {
        let covered = crate::proof::package_paths_at(&reader, check)
            .map(|package| crate::proof::cover_refs_with(check, package.as_deref(), &entries));
        let result = std::panic::catch_unwind(|| match (covered, expected) {
            (Ok(got), Ok(expected)) => {
                assert_eq!(got.into_iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), expected, "{name}");
            }
            (Err(why), Err(part)) => assert!(why.contains(part), "{name}: {why}"),
            (got, expected) => panic!("{name}: got {got:?}, expected {expected:?}"),
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "package manifest cases failed: {failures:?}");
}

#[test]
fn cover_refs_with_takes_a_package_resolved_by_the_selected_reader() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"pa\"\nkind = \"test\"\nrunner = \"cargo\"\nrun = \"cargo test -p pa\"\ncovers = \"package\"\npackage = \"pa\"\n");
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    repo.write("Cargo.lock", "lock\n");
    repo.write("crates/a/Cargo.toml", "[package]\nname = \"pa\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\npb = { path = \"../b\" }\n");
    repo.write("crates/b/Cargo.toml", "[package]\nname = \"pb\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    repo.write("crates/c/Cargo.toml", "[package]\nname = \"pc\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    for path in ["crates/a/src/lib.rs", "crates/b/src/lib.rs", "crates/c/src/lib.rs"] {
        repo.write(path, "pub fn example() {}\n");
    }
    repo.commit("fixture");
    let oid = repo.head();
    repo.write("crates/a/Cargo.toml", "[package]\nname = \"pa\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    let checked = checks::read_checks(
        &[checks::CheckFile {
            path: "jin.toml".into(),
            text: std::fs::read_to_string(repo.0.join("jin.toml")).unwrap(),
        }],
        &|path| repo.0.join(path).is_file(),
    );
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
    let mut entries = receipts::commit_entries(&repo.0, &oid, None).unwrap();
    for entry in &mut entries {
        if entry.path == "Cargo.toml" || entry.path.ends_with("/Cargo.toml") {
            match &mut entry.content {
                receipts::EntryContent::File { bytes, id, .. } => {
                    assert!(id.is_some(), "{} has no git id", entry.path);
                    bytes.clear();
                }
                other => panic!("{} is not a file: {other:?}", entry.path),
            }
        }
    }
    let commit = receipts::CommitReader::new(&repo.0, &oid).unwrap();
    let folder = runners::EntriesReader::at(&repo.0, &entries);
    let rows: [(&str, &dyn checks::RepoReader, &[&str]); 2] = [
        ("commit", &commit, &[
            "Cargo.lock", "Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs",
            "crates/b/Cargo.toml", "crates/b/src/lib.rs",
        ]),
        ("working copy", &folder, &[
            "Cargo.lock", "Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs",
        ]),
    ];
    for (name, reader, expected) in rows {
        let package = crate::proof::package_paths_at(reader, &checked.checks[0]).unwrap();
        let paths: Vec<_> = crate::proof::cover_refs_with(&checked.checks[0], package.as_deref(), &entries)
            .into_iter().map(|entry| entry.path.as_str()).collect();
        assert_eq!(paths, expected, "{name}");
    }
}

macro_rules! checks_glob_cases {
    ($( $name:ident: $file:expr, $covers:expr, $files:expr, $code:expr, $problem:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let repo = Scratch::repo();
                repo.write($file, &format!("{CHECK}covers = {}\n", $covers));
                for path in $files {
                    repo.write(path, "content\n");
                }
                repo.commit("fixture");
                let (code, out, err) = repo.run(&["checks"]);
                assert_eq!(code, $code, "{out} {err}");
                if let Some(problem) = $problem {
                    assert!(out.lines().any(|line| line == problem), "{out} {err}");
                }
            }
        )*
    };
}

checks_glob_cases! {
    checks_unmatched_root_glob: "jin.toml", "[\"src/*.rs\", \"nothing/*.rs\"]",
        ["src/a.rs"], 2, Some("jin.toml:5:23  covers \"nothing/*.rs\" matches no file  check the pattern");
    checks_unmatched_nested_glob: "sub/jin.toml", "[\"*.rs\"]",
        ["sub/a.txt"], 2, Some("sub/jin.toml:5:11  covers \"sub/*.rs\" matches no file  check the pattern");
    checks_matching_folder_glob: "jin.toml", "[\"src/*.rs\", \"gen?\"]",
        ["src/a.rs", "gen1/x.txt"], 0, None::<&str>;
}

#[test]
fn checks_covers_glob_matching_only_missing_files_is_a_note() {
    for sparse in [true, false] {
        let repo = Scratch::repo();
        repo.write("jin.toml", &format!("{CHECK}covers = [\"out/*.rs\"]\n"));
        repo.write("in/a.rs", "content\n");
        repo.write("out/a.rs", "content\n");
        repo.commit("fixture");
        if sparse {
            let result = repo.git(&["sparse-checkout", "set", "in"]);
            assert_eq!(result.code, Some(0), "{result:?}");
        } else {
            std::fs::remove_file(repo.0.join("out/a.rs")).unwrap();
        }
        assert!(!repo.0.join("out/a.rs").exists());

        let (code, out, err) = repo.run(&["checks"]);
        assert_eq!(code, 0, "sparse={sparse}: {out} {err}");
        let lines: Vec<_> = out.lines().collect();
        let note = "  note: jin.toml:5:11  covers \"out/*.rs\" matches no checked-out file";
        assert_eq!(lines.iter().filter(|line| line.contains("matches no checked-out file")).count(), 1, "sparse={sparse}: {out}");
        assert!(lines.windows(2).any(|pair| pair[0].starts_with("demo") && pair[1] == note), "sparse={sparse}: {out}");
    }
}
