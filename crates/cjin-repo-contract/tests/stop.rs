// codechi:test rit
use cjin_repo::{FileStates, Files, Repository};
use cjin_repo_git::Git;
use cjin_runner::{ended_by_stop, request_stop};
use std::process::Command;

#[test]
fn repository_reads_distinguish_a_bad_revision_from_a_stop() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    for args in [vec!["init", "-q"], vec!["commit", "--allow-empty", "-qm", "initial"]] {
        assert!(Command::new("git")
            .args(["-c", "user.name=F", "-c", "user.email=f@example.invalid"])
            .args(&args)
            .current_dir(top)
            .status().unwrap().success(), "git {args:?}");
    }
    let fake = repo_fake::Fake(Files::default(), FileStates::default(), [("HEAD".into(), FileStates::default())].into());
    let headed = repo_fake::Headed(
        repo_fake::Fake(Files::default(), FileStates::default(), [("HEAD".into(), FileStates::default())].into()),
        "0123456789012345678901234567890123456789".into(),
    );
    let repos: [(&str, &dyn Repository); 3] = [("Git", &Git), ("Fake", &fake), ("Headed", &headed)];
    for (name, repo) in repos {
        let error = repo.file_states_at(top, "no-such-revision").unwrap_err();
        assert!(!ended_by_stop(&error), "{name}: {error}");
        assert!(error.contains("no-such-revision is not a revision here"), "{name}: {error}");
    }
    request_stop();
    for (name, repo) in repos {
        for (read, error) in [
            ("files", repo.files(top).unwrap_err()),
            ("left_out_files", repo.left_out_files(top).unwrap_err()),
            ("file_states", repo.file_states(top).unwrap_err()),
            ("file_states_at", repo.file_states_at(top, "HEAD").unwrap_err()),
            ("blobs", repo.blobs(top, &[]).unwrap_err()),
            ("live_set", repo.live_set(top).map(|_| ()).unwrap_err()),
            ("head", repo.head(top).map(|_| ()).unwrap_err()),
        ] {
            assert!(ended_by_stop(&error), "{name}.{read}: {error}");
            if name == "Fake" || name == "Headed" {
                assert_eq!(error, "a git read was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", "{name}.{read}");
            }
        }
    }
}
