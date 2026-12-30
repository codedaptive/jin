// codechi:test zut
use crate::GitView;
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
    fn names(&self, folder: &Path) -> Result<BTreeSet<String>, String> {
        let data = self.data.read().unwrap();
        if data.unreadable.contains(folder) {
            return Err(format!("cannot read {}", folder.display()));
        }
        if !data.folders.contains(folder) {
            return Ok(BTreeSet::new());
        }
        Ok(data.folders.iter().chain(&data.files).filter_map(|path| {
            path.strip_prefix(folder).ok()?.components().next()
                .map(|name| name.as_os_str().to_string_lossy().into_owned())
        }).collect())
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

fn names(values: &[&str]) -> BTreeSet<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn git_view_contract(view: &dyn GitView, root: &Path, change: impl Fn(Change)) {
    for folder in ["", "nested", "nested/deep", "other", "empty", "blocked"] {
        change(Change::Folder(root.join(folder)));
    }
    for file in ["top.txt", "nested/child.txt", "nested/deep/leaf.txt", "other/neighbor.txt"] {
        change(Change::Add(root.join(file)));
    }
    change(Change::Unreadable(root.join("blocked")));

    assert_eq!(view.names(root).unwrap(), names(&["blocked", "empty", "nested", "other", "top.txt"]));
    assert_eq!(view.names(&root.join("nested")).unwrap(), names(&["child.txt", "deep"]));
    assert_eq!(view.names(&root.join("nested/deep")).unwrap(), names(&["leaf.txt"]));
    assert_eq!(view.names(&root.join("other")).unwrap(), names(&["neighbor.txt"]));
    assert_eq!(view.names(&root.join("empty")).unwrap(), names(&[]));
    assert_eq!(view.names(&root.join("absent")), Ok(names(&[])));
    assert!(view.names(&root.join("blocked")).is_err());

    change(Change::Add(root.join("nested/created.txt")));
    change(Change::Remove(root.join("nested/child.txt")));
    assert_eq!(view.names(&root.join("nested")).unwrap(), names(&["created.txt", "deep"]));
    assert_eq!(view.names(&root.join("nested/deep")).unwrap(), names(&["leaf.txt"]));
    assert_eq!(view.names(&root.join("other")).unwrap(), names(&["neighbor.txt"]));
    assert_eq!(view.names(root).unwrap(), names(&["blocked", "empty", "nested", "other", "top.txt"]));

    change(Change::Remove(root.join("other/neighbor.txt")));
    assert_eq!(view.names(&root.join("other")).unwrap(), names(&[]));
    assert!(view.names(&root.join("blocked")).is_err());
}

#[test]
fn live_git_view_obeys_the_contract() {
    let view = LiveGitView::default();
    let root = std::env::temp_dir().join("jin-git-view-contract");
    git_view_contract(&view, &root, |change| view.change(change));
}
