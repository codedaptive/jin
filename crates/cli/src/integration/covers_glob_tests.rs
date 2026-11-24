use super::scratch_repo::{Scratch, CHECK};

#[test]
fn cover_of_matches_files_and_folders() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", &format!("{CHECK}covers = [\"src/*.rs\", \"gen?\"]\n"));
    for path in [
        "src/a.rs", "src/b.txt", "src/sub/b.rs", "gen1/x.txt", "gen1/deep/y.txt", "gen22/z.txt", "README",
    ] {
        repo.write(path, "content\n");
    }
    repo.commit("fixture");
    let checked = checks::read_checks(
        &[checks::CheckFile {
            path: "tensile.toml".into(),
            text: std::fs::read_to_string(repo.0.join("tensile.toml")).unwrap(),
        }],
        &|path| repo.0.join(path).is_file(),
    );
    assert!(checked.problems.is_empty(), "{:?}", checked.problems);
    let check = &checked.checks[0];
    let covered = runners::cover::read_covered_code(check, &repo.0).unwrap();
    let paths: Vec<_> = crate::proof::cover_of(check, &covered.entries)
        .unwrap()
        .into_iter()
        .map(|entry| entry.path)
        .collect();
    assert_eq!(paths, ["gen1/deep/y.txt", "gen1/x.txt", "src/a.rs"]);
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
    checks_unmatched_root_glob: "tensile.toml", "[\"src/*.rs\", \"nothing/*.rs\"]",
        ["src/a.rs"], 2, Some("tensile.toml:5:23  covers \"nothing/*.rs\" matches no file  check the pattern");
    checks_unmatched_nested_glob: "sub/tensile.toml", "[\"*.rs\"]",
        ["sub/a.txt"], 2, Some("sub/tensile.toml:5:11  covers \"sub/*.rs\" matches no file  check the pattern");
    checks_matching_folder_glob: "tensile.toml", "[\"src/*.rs\", \"gen?\"]",
        ["src/a.rs", "gen1/x.txt"], 0, None::<&str>;
}

#[test]
fn checks_covers_glob_matching_only_missing_files_is_a_note() {
    for sparse in [true, false] {
        let repo = Scratch::repo();
        repo.write("tensile.toml", &format!("{CHECK}covers = [\"out/*.rs\"]\n"));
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
        let note = "  note: tensile.toml:5:11  covers \"out/*.rs\" matches no checked-out file";
        assert_eq!(lines.iter().filter(|line| line.contains("matches no checked-out file")).count(), 1, "sparse={sparse}: {out}");
        assert!(lines.windows(2).any(|pair| pair[0].starts_with("demo") && pair[1] == note), "sparse={sparse}: {out}");
    }
}
