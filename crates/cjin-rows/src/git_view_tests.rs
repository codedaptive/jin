// codechi:test zut
use crate::{GitListing, GitView};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[derive(Default)]
struct LiveData {
    folders: BTreeSet<PathBuf>,
    files: BTreeSet<PathBuf>,
    unreadable: BTreeSet<PathBuf>,
}

#[derive(Default)]
struct LiveGitView {
    data: RwLock<LiveData>,
}

impl GitView for LiveGitView {
    fn names(&self, folder: &Path) -> Result<GitListing, String> {
        let data = self.data.read().unwrap();
        if data.unreadable.contains(folder) {
            return Err(format!("cannot read {}", folder.display()));
        }
        if !data.folders.contains(folder) {
            return Ok(GitListing::Absent);
        }
        Ok(GitListing::Names(data.files.iter().filter_map(|path| {
            path.strip_prefix(folder).ok()?.components().next()
                .map(|name| name.as_os_str().to_string_lossy().into_owned())
        }).collect()))
    }
}

enum Change {
    Folder(PathBuf),
    Add(PathBuf),
    Remove(PathBuf),
    Unreadable(PathBuf),
}

impl LiveGitView {
    fn change(&self, change: Change) {
        let mut data = self.data.write().unwrap();
        match change {
            Change::Folder(path) => { data.folders.insert(path); }
            Change::Add(path) => { data.files.insert(path); }
            Change::Remove(path) => { data.files.remove(&path); }
            Change::Unreadable(path) => { data.unreadable.insert(path); }
        }
    }
}

fn names(values: &[&str]) -> GitListing {
    GitListing::Names(values.iter().map(|value| (*value).to_owned()).collect())
}

fn git_view_contract(
    root: &Path,
    change: impl Fn(Change),
    judgment: impl Fn(&[PathBuf]) -> Vec<Result<GitListing, String>>,
) {
    let check = |rows: Vec<(&str, Option<GitListing>)>| {
        let folders: Vec<_> = rows.iter().map(|(folder, _)| root.join(folder)).collect();
        let results = judgment(&folders);
        assert_eq!(results.len(), rows.len());
        for ((folder, expected), result) in rows.into_iter().zip(results) {
            match expected {
                Some(expected) => assert_eq!(result, Ok(expected), "{folder}"),
                None => assert!(result.is_err(), "{folder}: {result:?}"),
            }
        }
    };
    for folder in ["", "nested", "nested/deep", "other", "empty", "blocked"] {
        change(Change::Folder(root.join(folder)));
    }
    for file in ["top.txt", "nested/child.txt", "nested/deep/leaf.txt", "other/neighbor.txt"] {
        change(Change::Add(root.join(file)));
    }
    change(Change::Unreadable(root.join("blocked")));

    check(vec![
        ("", Some(names(&["nested", "other", "top.txt"]))),
        ("nested", Some(names(&["child.txt", "deep"]))),
        ("nested/deep", Some(names(&["leaf.txt"]))),
        ("other", Some(names(&["neighbor.txt"]))),
        ("empty", Some(names(&[]))),
        ("absent", Some(GitListing::Absent)),
        ("blocked", None),
    ]);

    change(Change::Add(root.join("nested/created.txt")));
    change(Change::Remove(root.join("nested/child.txt")));
    check(vec![
        ("nested", Some(names(&["created.txt", "deep"]))),
        ("nested/deep", Some(names(&["leaf.txt"]))),
        ("other", Some(names(&["neighbor.txt"]))),
        ("", Some(names(&["nested", "other", "top.txt"]))),
    ]);

    change(Change::Remove(root.join("other/neighbor.txt")));
    check(vec![
        ("", Some(names(&["nested", "top.txt"]))),
        ("other", Some(names(&[]))),
        ("blocked", None),
    ]);
}

#[test]
fn live_git_view_obeys_the_contract() {
    let view = LiveGitView::default();
    let root = std::env::temp_dir().join("jin-git-view-contract");
    git_view_contract(&root, |change| view.change(change), |folders| {
        folders.iter().map(|folder| view.names(folder)).collect()
    });
}
