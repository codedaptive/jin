use std::fs;

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use receipts::Verdict;

#[test]
fn proven_finds_pytest_receipt_at_head_with_python_pin() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", "[[check]]\nid = \"demo\"\nkind = \"test\"\nrunner = \"pytest\"\ncovers = [\"tests\"]\nrun = \"sh -c 'printf \\\"1 passed in 0.03s\\\\n\\\"'\"\ntools = []\n");
    repo.write(".gitignore", "/.tensile/\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo.write(".python-version", "3.12\n");
    repo.commit("fixture");
    let before = repo.git(&["status", "--porcelain", "--", "tests"]);
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(repo.git(&["status", "--porcelain", "--", "tests"]).stdout, before.stdout);
    let path = fs::read_dir(repo.0.join("validation/tensile/demo")).unwrap().map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "json")).unwrap();
    let id = path.file_stem().unwrap().to_str().unwrap();
    repo.commit("receipt");
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(id), "{out}");
}

#[test]
fn proven_reads_head_and_full_hash_without_store() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.commit("receipts");
    let head = repo.head();
    for commit in ["HEAD", head.as_str()] {
        let (code, out, err) = repo.run(&["proven", commit]);
        assert_eq!(code, 0, "{commit}: {out} {err}");
        assert!(out.contains(&id), "{out}");
    }
    fs::remove_dir_all(repo.0.join(".tensile")).unwrap();
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id), "{out}");
}

#[test]
fn proven_answers_for_the_commit_not_the_working_folder() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.commit("receipts");
    repo.write("src/a.txt", "two\n");
    repo.write("src/b.txt", "untracked\n");
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id), "{out}");
}

#[test]
fn proven_sealed_counts_only_sealed_runs() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.commit("unsealed receipt");
    let (code, out, err) = repo.run(&["proven", "HEAD", "--sealed"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains(&format!("receipt {id} is not of a sealed run: tn run --sealed demo")), "{out}");
}

#[test]
fn proven_rejects_unknown_commit() {
    let repo = Scratch::fixture();
    repo.commit("initial");
    let (code, out, err) = repo.run(&["proven", "nosuch"]);
    assert_eq!(code, 2, "{out} {err}");
}

#[test]
fn proven_committed_failed_receipt() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Failed, &[]);
    repo.commit("failed receipt");
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 1, "{out} {err}");
}

#[test]
fn proven_committed_without_receipt() {
    let repo = Scratch::fixture();
    repo.commit("without receipt");
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 6, "{out} {err}");
}

macro_rules! m2_signed_proven_cases {
    ($( $name:ident: $signed:expr, $garbage:expr, $args:expr, $code:expr, $word:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let repo = Scratch::repo();
                assert_eq!(repo.git(&["branch", "-M", "main"]).code, Some(0));
                let check = format!("{CHECK}{}", if $signed { "signed = true\n" } else { "" });
                repo.write("tensile.toml", &check);
                repo.write(".gitignore", "/.tensile/\n");
                repo.write("src/a.txt", "one\n");
                repo.commit("fixture");
                let (code, out, err) = repo.run(&["run"]);
                assert_eq!(code, 0, "{out} {err}");
                let path = fs::read_dir(repo.0.join("validation/tensile/demo")).unwrap()
                    .map(|entry| entry.unwrap().path())
                    .find(|path| path.extension().is_some_and(|ext| ext == "json")).unwrap();
                let id = path.file_stem().unwrap().to_str().unwrap();
                if $garbage {
                    repo.write(&format!("validation/tensile/demo/{id}.json.minisig"), "garbage\n");
                }
                repo.commit("receipt");
                let (code, out, err) = repo.run($args);
                assert_eq!(code, $code, "{out} {err}");
                if let Some(word) = $word {
                    assert!(out.contains(word), "missing {word:?}: {out} {err}");
                } else {
                    assert!(out.contains(id), "{out} {err}");
                    assert!(!out.contains("unsigned"), "{out} {err}");
                }
            }
        )*
    };
}

m2_signed_proven_cases! {
    m2_signed_proven_unsigned: true, false, &["proven", "HEAD"], 6, Some("unsigned");
    m2_signed_proven_bad_signature: true, true, &["proven", "HEAD"], 6, Some("bad signature");
    m2_signed_proven_missing_trust: true, false, &["proven", "HEAD", "--trust", "nosuchref"], 2, Some("validation/tensile.pub");
    m2_signed_proven_existing_trust: true, false, &["proven", "HEAD", "--trust", "main"], 6, Some("unsigned");
    m2_signed_proven_unrestricted: false, false, &["proven", "HEAD"], 0, None::<&str>;
}

#[test]
fn m2_proven_package_manifest_blob_read_failure_is_broken() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", "[[check]]\nid = \"demo\"\nkind = \"test\"\nrunner = \"cargo\"\nrun = \"cargo test\"\ncovers = \"package\"\npackage = \"nested\"\n");
    repo.write("nested/Cargo.toml", "[package]\nname = \"nested\"\nversion = \"0.1.0\"\n");
    repo.commit("fixture");
    let blob = repo.git(&["rev-parse", "HEAD:nested/Cargo.toml"]);
    assert_eq!(blob.code, Some(0), "{blob:?}");
    let id = String::from_utf8(blob.stdout).unwrap();
    let id = id.trim();
    fs::remove_file(repo.0.join(".git/objects").join(&id[..2]).join(&id[2..])).unwrap();
    assert_ne!(repo.git(&["cat-file", "-e", id]).code, Some(0));
    let (code, out, err) = repo.run(&["proven", "HEAD"]);
    assert_eq!(code, 5, "{out} {err}");
}
