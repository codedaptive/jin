// codechi:test zit
mod git_view_names {
    use cjin_evaluator::RepositoryGitView;
    use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
    use cjin_rows::{GitListing, GitView};
    use procio::{RunFault, StopKind};
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::sync::Mutex;

    fn fake(files: Files) -> repo_fake::Fake {
        repo_fake::Fake(files, FileStates::default(), Default::default())
    }

    fn names(values: &[&str]) -> BTreeSet<String> {
        values.iter().map(|s| (*s).to_owned()).collect()
    }

    struct ChangingRepo {
        state: Mutex<(Result<Files, RunFault>, usize)>,
    }

    impl Repository for ChangingRepo {
        fn head(&self, _: &Path) -> Result<Option<String>, RunFault> { Ok(None) }
        fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { CommitAnswer::NoCommit }
        fn files(&self, _: &Path) -> Result<Files, RunFault> {
            let mut state = self.state.lock().unwrap();
            state.1 += 1;
            state.0.clone()
        }
        fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { Ok(FileStates::default()) }
        fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { Ok(FileStates::default()) }
    }

    #[test]
    fn names_follow_the_walk() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for dir in ["empty", ".untracked", ".tracked", "nested", "state"] {
            std::fs::create_dir(root.join(dir)).unwrap();
        }
        for file in ["ignored.txt", "visible.txt", ".tracked/file", ".untracked/file", "nested/item", "state/private"] {
            std::fs::write(root.join(file), b"x").unwrap();
        }
        let repo = fake(Files {
            tracked: names(&[".tracked/file"]),
            visible: names(&[".tracked/file", ".untracked/file", "nested/item", "state/private", "visible.txt"]),
            ignored: names(&["ignored.txt"]),
        });
        let state = root.join("state");
        let view = RepositoryGitView::new(root, &repo, Some(&state));
        for (case, folder, expected) in [
            ("visible passed-over child omitted, tracked and visible controls kept", "", names(&[".tracked", "nested", "visible.txt"])),
            ("visible descendant", "nested", names(&["item"])),
            ("empty folder", "empty", names(&[])),
        ] {
            assert_eq!(view.names(&root.join(folder)), Ok(GitListing::Names(expected)), "{case}");
        }
    }

    #[test]
    fn names_unreadable_folder_is_err() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("not-a-folder");
        std::fs::write(&path, b"x").unwrap();
        let repo = fake(Files::default());
        let view = RepositoryGitView::new(tmp.path(), &repo, None);
        assert!(view.names(&path).is_err());
    }

    #[test]
    fn names_tell_absent_from_empty() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir(tmp.path().join("empty")).unwrap();
        let repo = fake(Files::default());
        let view = RepositoryGitView::new(tmp.path(), &repo, None);
        for (folder, expected) in [("absent", GitListing::Absent), ("empty", GitListing::Names(names(&[])))] {
            assert_eq!(view.names(&tmp.path().join(folder)), Ok(expected), "{folder}");
        }
    }

    #[test]
    fn names_failing_files_is_err_for_every_folder() {
        for fault in [RunFault::Failed("files failed".into()), RunFault::Stopped(StopKind::Bound, "files stopped".into())] {
            let tmp = tempfile::tempdir().unwrap();
            std::fs::create_dir(tmp.path().join("nested")).unwrap();
            let message = fault.message().to_owned();
            let repo = ChangingRepo { state: Mutex::new((Err(fault), 0)) };
            let view = RepositoryGitView::new(tmp.path(), &repo, None);
            for folder in ["", "nested", "absent", "nested"] {
                let error = view.names(&tmp.path().join(folder)).unwrap_err();
                assert!(error.contains(&message), "{folder}: {error}");
                repo.state.lock().unwrap().0 = Ok(Files::default());
            }
            assert_eq!(repo.state.lock().unwrap().1, 1);
        }
    }

    #[test]
    fn names_live_at_settle() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir(root.join(".late")).unwrap();
        std::fs::create_dir(root.join("nested")).unwrap();
        let repo = ChangingRepo { state: Mutex::new((Ok(Files::default()), 0)) };
        let view = RepositoryGitView::new(root, &repo, None);
        std::fs::write(root.join(".late/file"), b"x").unwrap();
        repo.state.lock().unwrap().0 = Ok(Files {
            tracked: names(&[".late/file"]), visible: names(&[".late/file"]), ..Files::default()
        });
        assert_eq!(view.names(root), Ok(GitListing::Names(names(&[".late"]))));
        assert_eq!(view.names(&root.join("nested")), Ok(GitListing::Names(names(&[]))));
        assert_eq!(repo.state.lock().unwrap().1, 1);
        repo.state.lock().unwrap().0 = Ok(Files::default());
        let fresh = RepositoryGitView::new(root, &repo, None);
        assert_eq!(fresh.names(root), Ok(GitListing::Names(names(&[]))));
        assert_eq!(repo.state.lock().unwrap().1, 2);
    }
}
