use std::path::Path;

use serde_json::Value;

use super::scratch_repo::{Scratch, CHECK};

#[test]
fn untracked_check_file_git_add_is_pasteable() {
    let repo = Scratch::repo();
    repo.write("README.txt", "fixture\n");
    repo.commit("fixture");
    repo.write("it's here/jin.toml", CHECK);

    let (code, out, err) = repo.run(&["checks", "--json"]);
    assert_eq!(code, 2, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    let next = answer["next"].as_str().unwrap();
    assert_eq!(next, r"git add 'it'\''s here/jin.toml', then: ccjin checks");
    let command = next.split_once(", then:").unwrap().0;
    let added = super::run_printed_in_sh::run_printed_in_sh(Path::new("/bin/sh"), command, &repo.0);
    assert_eq!(added.code, Some(0), "{added:?}");
    let tracked = repo.git(&["ls-files", "--", "it's here/jin.toml"]);
    assert_eq!(tracked.code, Some(0), "{tracked:?}");
    assert_eq!(tracked.stdout, b"it's here/jin.toml\n");
}

#[test]
fn cone_sparse_checkout_add_is_pasteable() {
    if !super::child_path::child_path(
        "integration::pasted_quoted_paths_tests::cone_sparse_checkout_add_is_pasteable", false,
    ) {
        return;
    }
    let repo = Scratch::repo();
    repo.write("in/keep.txt", "keep\n");
    repo.write(
        "it's here/jin.toml",
        "[[check]]\nid = \"nested\"\nkind = \"command\"\nrun = \"git status\"\ncovers = [\"data.txt\"]\n",
    );
    repo.write("it's here/data.txt", "data\n");
    repo.commit("fixture");
    let sparse = repo.git(&["sparse-checkout", "set", "--cone", "in"]);
    assert_eq!(sparse.code, Some(0), "{sparse:?}");
    assert!(!repo.0.join("it's here/jin.toml").exists());

    let (code, out, err) = repo.run(&["run", "nested", "--json"]);
    assert_eq!(code, 2, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    let next = answer["next"].as_str().unwrap();
    assert_eq!(next, r"git sparse-checkout add 'it'\''s here'");
    let added = super::run_printed_in_sh::run_printed_in_sh(Path::new("/bin/sh"), next, &repo.0);
    assert_eq!(added.code, Some(0), "{added:?}");
    assert!(repo.0.join("it's here/jin.toml").is_file());
    assert!(repo.0.join("it's here/data.txt").is_file());
}
