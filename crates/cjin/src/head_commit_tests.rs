// codechi:test zit
use crate::head_commit::head_commit;
use std::process::Command;

#[test]
fn head_commit_returns_the_head_none_for_an_unborn_repo_or_an_error_outside_one() {
    for (name, committed) in [("one commit", true), ("no commit", false)] {
        let temp = tempfile::tempdir().unwrap();
        let top = temp.path();
        assert!(Command::new("git").current_dir(top).args(["init", "-q"]).status().unwrap().success(), "{name}");
        let expected = if committed {
            assert!(Command::new("git").current_dir(top)
                .args(["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgsign=false",
                    "commit", "--allow-empty", "-qm", "initial"])
                .status().unwrap().success(), "{name}");
            let head = Command::new("git").current_dir(top).args(["rev-parse", "HEAD"]).output().unwrap();
            assert!(head.status.success(), "{name}");
            Some(String::from_utf8(head.stdout).unwrap().trim().to_owned())
        } else {
            None
        };
        assert_eq!(head_commit(top), Ok(expected), "{name}");
    }
    let plain = tempfile::tempdir().unwrap();
    assert!(head_commit(plain.path()).is_err(), "not a repository");
}
