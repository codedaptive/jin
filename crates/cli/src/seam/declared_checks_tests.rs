use super::declared_checks::declared_checks;
use super::SeamError;
use crate::integration::scratch_repo::{Scratch, CHECK};

#[test]
fn declared_checks_reads_the_repository() {
    let outside = Scratch::new();
    assert_eq!(declared_checks(&outside.0).unwrap_err(), SeamError::NotGitRepo);

    let empty = Scratch::repo();
    assert_eq!(declared_checks(&empty.0).unwrap_err(), SeamError::NoCheckFile);

    let repo = Scratch::repo();
    repo.write("jin.toml", CHECK);
    repo.add("jin.toml");
    repo.write("src/a.txt", "one\n");
    let d = declared_checks(&repo.0).unwrap();
    let ids: Vec<&str> = d.checked.checks.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["demo"]);
}

#[test]
fn declared_checks_lists_paths_not_checked_out() {
    let repo = Scratch::repo();
    repo.write("jin.toml", CHECK);
    for path in ["in/a.rs", "out/a.rs", "d.rs"] {
        repo.write(path, "content\n");
    }
    let steps: [&[&str]; 3] = [
        &["add", "-A"],
        &["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "fixture"],
        &["sparse-checkout", "set", "in"],
    ];
    for args in steps {
        let output = repo.git(args);
        assert_eq!(output.code, Some(0), "{args:?} {output:?}");
    }
    std::fs::remove_file(repo.0.join("d.rs")).unwrap();
    assert_eq!(declared_checks(&repo.0).unwrap().not_checked_out, ["d.rs", "out/a.rs"]);
}

#[test]
fn declared_checks_reads_a_left_out_check_file() {
    let repo = Scratch::repo();
    repo.write("jin.toml", CHECK);
    repo.write("out/jin.toml", "[[check]]\nid = \"nested\"\nkind = \"command\"\nrun = \"git status\"\n");
    repo.write("in/a.rs", "content\n");
    let steps: [&[&str]; 3] = [
        &["add", "-A"],
        &["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "fixture"],
        &["sparse-checkout", "set", "in"],
    ];
    for args in steps {
        let output = repo.git(args);
        assert_eq!(output.code, Some(0), "{args:?} {output:?}");
    }
    assert!(!repo.0.join("out/jin.toml").exists());
    let d = declared_checks(&repo.0).unwrap();
    let mut ids: Vec<&str> = d.checked.checks.iter().map(|c| c.id.as_str()).collect();
    ids.sort();
    assert_eq!(ids, ["demo", "nested"]);
    assert!(d.files.iter().any(|f| f.path == "out/jin.toml"), "{:?}", d.files);
}
