use super::run_inputs_for::run_inputs_for;
use crate::integration::scratch_repo::Scratch;
use crate::record::adhoc_check;

fn commit_all(repo: &Scratch) -> String {
    assert_eq!(repo.git(&["add", "-A"]).code, Some(0));
    let commit = repo.git(&["-c", "user.name=zut", "-c", "user.email=zut@example.invalid", "commit", "-q", "-m", "c"]);
    assert_eq!(commit.code, Some(0), "{commit:?}");
    String::from_utf8(repo.git(&["rev-parse", "HEAD"]).stdout).unwrap().trim().to_string()
}

#[test]
fn run_inputs_for_reads_the_commit_and_whether_the_folder_is_clean() {
    let repo = Scratch::repo();
    let check = adhoc_check(&["sh".to_string(), "-c".to_string(), "exit 0".to_string()]);
    let before_any_commit = run_inputs_for(&repo.0, &check);
    assert_eq!(before_any_commit.commit, None);
    repo.write("a.txt", "one\n");
    let head = commit_all(&repo);
    let clean = run_inputs_for(&repo.0, &check);
    assert_eq!(clean.commit.as_deref(), Some(head.as_str()));
    assert_eq!(clean.clean, Some(true));
    assert!(clean.tools.is_empty(), "{:?}", clean.tools);
    assert_eq!(clean.scrub.repo_root, repo.0);
    let cargo_check = adhoc_check(&["cargo".into(), "test".into()]);
    let tools = run_inputs_for(&repo.0, &cargo_check).tools;
    assert_eq!(tools.keys().map(String::as_str).collect::<Vec<_>>(), ["cargo", "rustc"]);
    for version in tools.values() {
        assert!(version.as_bytes().first().is_some_and(u8::is_ascii_digit), "{tools:?}");
    }
    repo.write("b.txt", "untracked\n");
    assert_eq!(run_inputs_for(&repo.0, &check).clean, Some(false));
    std::fs::remove_file(repo.0.join("b.txt")).unwrap();
    repo.write("a.txt", "two\n");
    assert_eq!(run_inputs_for(&repo.0, &check).clean, Some(false));
}
