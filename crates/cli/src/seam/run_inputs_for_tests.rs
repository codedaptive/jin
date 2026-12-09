use super::run_inputs_for::run_inputs_for;
use crate::integration::scratch_repo::Scratch;

fn commit_all(repo: &Scratch) -> String {
    assert_eq!(repo.git(&["add", "-A"]).code, Some(0));
    let commit = repo.git(&["-c", "user.name=zut", "-c", "user.email=zut@example.invalid", "commit", "-q", "-m", "c"]);
    assert_eq!(commit.code, Some(0), "{commit:?}");
    String::from_utf8(repo.git(&["rev-parse", "HEAD"]).stdout).unwrap().trim().to_string()
}

#[test]
fn run_inputs_for_reads_the_commit_and_whether_the_folder_is_clean() {
    let repo = Scratch::repo();
    let before_any_commit = run_inputs_for(&repo.0);
    assert_eq!(before_any_commit.log, receipts::LogPart::default());
    assert_eq!(before_any_commit.build, receipts::TimeAnswer::NotObserved);
    assert_eq!(before_any_commit.commit, None);
    // No commit to compare against and no file in the folder: it holds no edit of its own (spec s7 `code`).
    assert_eq!(before_any_commit.clean, Some(true));
    repo.write("a.txt", "one\n");
    // A file git neither tracks nor ignores is the folder's own edit, commit or none (spec s7 `code`).
    assert_eq!(run_inputs_for(&repo.0).clean, Some(false));
    let head = commit_all(&repo);
    let clean = run_inputs_for(&repo.0);
    assert_eq!(clean.commit.as_deref(), Some(head.as_str()));
    assert_eq!(clean.clean, Some(true));
    assert!(clean.tools.is_empty(), "{:?}", clean.tools);
    assert_eq!(clean.scrub.repo_root, repo.0);
    repo.write("b.txt", "untracked\n");
    assert_eq!(run_inputs_for(&repo.0).clean, Some(false));
    std::fs::remove_file(repo.0.join("b.txt")).unwrap();
    repo.write("a.txt", "two\n");
    assert_eq!(run_inputs_for(&repo.0).clean, Some(false));
}
