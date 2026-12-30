use cjin_rows::{GitListing, GitView};

mod contract {
    include!("../../cjin-rows/src/git_view_tests.rs");

    #[test]
    fn repository_git_view_obeys_the_contract() {
        use cjin_evaluator::RepositoryGitView;
        use cjin_repo::{FileStates, Files};
        use std::fs;
        #[cfg(unix)]
        use std::os::unix::fs::{symlink, PermissionsExt};

        #[cfg(unix)]
        struct Restore(PathBuf, fs::Permissions);
        #[cfg(unix)]
        impl Drop for Restore {
            fn drop(&mut self) {
                fs::set_permissions(&self.0, self.1.clone()).unwrap();
            }
        }

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let visible = std::cell::RefCell::new(BTreeSet::<PathBuf>::new());
        #[cfg(unix)]
        let restore = std::cell::RefCell::new(None::<Restore>);
        git_view_contract(root, |change| match change {
            Change::Folder(path) => fs::create_dir_all(path).unwrap(),
            Change::Add(path) => {
                fs::write(&path, b"x").unwrap();
                visible.borrow_mut().insert(path);
            }
            Change::Remove(path) => {
                fs::remove_file(&path).unwrap();
                visible.borrow_mut().remove(&path);
            }
            Change::Unreadable(path) => {
                #[cfg(unix)]
                {
                    let permissions = fs::metadata(&path).unwrap().permissions();
                    *restore.borrow_mut() = Some(Restore(path.clone(), permissions.clone()));
                    fs::set_permissions(&path, fs::Permissions::from_mode(0)).unwrap();
                    if fs::read_dir(&path).is_ok() {
                        drop(restore.borrow_mut().take());
                        fs::remove_dir(&path).unwrap();
                        symlink("blocked", &path).unwrap();
                    }
                }
                #[cfg(not(unix))]
                {
                    fs::remove_dir(&path).unwrap();
                    fs::write(&path, b"x").unwrap();
                }
            }
        }, |folders| {
            let paths = visible.borrow().iter().map(|path| {
                path.strip_prefix(root).unwrap().to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/")
            }).collect();
            let repo = repo_fake::Fake(Files { visible: paths, ..Files::default() }, FileStates::default(), Default::default());
            let view = RepositoryGitView::new(root, &repo, None);
            folders.iter().map(|folder| view.names(folder)).collect()
        });
    }
}
