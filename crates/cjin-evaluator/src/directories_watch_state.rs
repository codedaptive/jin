use super::directories_watch_backend::DirectoryHint;
use crate::{folder_entries::folder_entries, list_state::members, missing::missing, watch::watch_paths::WatchPaths};
use cjin_rows::{CannotWatch, WatchSignal, ABSENT, UNREADABLE};
use read_regular::PathShape;
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, time::{Instant, SystemTime}};

#[cfg(test)]
#[path = "directories_watch_state_tests.rs"]
mod directories_watch_state_tests;

type Identity = (u64, Option<SystemTime>);
type Change<'a> = dyn FnMut(&[PathBuf], &[PathBuf]) -> Vec<CannotWatch> + 'a;
type Read<'a> = dyn FnMut(&Path) -> Option<Capture> + 'a;

#[derive(Clone, Default)]
pub(super) struct Capture {
    identity: Identity,
    names: BTreeSet<String>,
    unreadable: bool,
    children: BTreeMap<PathBuf, Identity>,
}

#[derive(Default)]
pub(super) struct DirectoriesWatchState {
    roots: BTreeSet<PathBuf>,
    folders: BTreeMap<PathBuf, Capture>,
}

impl DirectoriesWatchState {
    pub(super) fn start(&mut self, roots: &[PathBuf], change: &mut Change<'_>, read: &mut Read<'_>) -> Vec<WatchSignal> {
        self.roots = roots.iter().cloned().collect();
        self.walk(roots.to_vec(), change, read)
    }

    pub(super) fn take(&mut self, hint: DirectoryHint, since: Instant, change: &mut Change<'_>, read: &mut Read<'_>)
        -> Vec<WatchSignal> {
        match hint {
            DirectoryHint::Lost(folder) => vec![WatchSignal::Lost { since, folder }],
            #[cfg(not(target_os = "macos"))]
            DirectoryHint::Refused(fault) => vec![refusal(fault)],
            DirectoryHint::Folders(mut folders) => {
                folders.retain(|folder| self.folders.contains_key(folder));
                self.walk(folders, change, read)
            }
        }
    }

    fn walk(&mut self, mut level: Vec<PathBuf>, change: &mut Change<'_>, read: &mut Read<'_>) -> Vec<WatchSignal> {
        let (mut signals, mut seen) = (Vec::new(), BTreeSet::new());
        while !level.is_empty() {
            level.retain(|folder| seen.insert(folder.clone()));
            let new: Vec<_> = level.iter().filter(|folder| !self.folders.contains_key(*folder)).cloned().collect();
            let faults = change(&[], &new);
            level = level.into_iter().flat_map(|folder| self.visit(folder, change, read, &mut signals)).collect();
            signals.extend(faults.into_iter().map(refusal));
        }
        self.sweep(change);
        signals
    }

    fn visit(&mut self, folder: PathBuf, change: &mut Change<'_>, read: &mut Read<'_>, signals: &mut Vec<WatchSignal>)
        -> Vec<PathBuf> {
        let one = std::slice::from_ref(&folder);
        let held = self.folders.remove(&folder);
        let mut found = read(&folder);
        let replaced = |(old, now): (&Capture, &Capture)| now.identity != Identity::default() && now.identity != old.identity;
        if held.as_ref().zip(found.as_ref()).is_some_and(replaced) {
            signals.extend(change(one, one).into_iter().map(refusal));
            found = read(&folder);
        }
        let gone = found.is_none();
        let (before, mut after) = (held.unwrap_or_default(), found.unwrap_or_default());
        if (&before.names, before.unreadable) != (&after.names, after.unreadable) {
            let names = if after.unreadable { Err(UNREADABLE.to_owned()) } else { Ok(after.names.clone()) };
            signals.push(WatchSignal::Folder { folder: folder.clone(), names });
        }
        let mut next = Vec::new();
        if after.unreadable {
            after.children = before.children;
        } else {
            next.extend(before.children.into_keys().filter(|child| !after.children.contains_key(child)));
        }
        if gone {
            change(one, &[]);
            return next;
        }
        next.extend(after.children.iter()
            .filter(|(child, identity)| self.folders.get(*child).is_none_or(|held| held.identity != **identity))
            .map(|(child, _)| child.clone()));
        self.folders.insert(folder, after);
        next
    }

    fn sweep(&mut self, change: &mut Change<'_>) {
        let (mut kept, mut pending) = (BTreeSet::new(), self.roots.iter().cloned().collect::<Vec<_>>());
        while let Some(folder) = pending.pop() {
            let Some(held) = self.folders.get(&folder) else { continue };
            if kept.insert(folder) {
                pending.extend(held.children.keys().cloned());
            }
        }
        let stale: Vec<_> = self.folders.keys().filter(|folder| !kept.contains(*folder)).cloned().collect();
        change(&stale, &[]);
        self.folders.retain(|folder, _| kept.contains(folder));
    }
}

fn refusal(CannotWatch { folder, cause }: CannotWatch) -> WatchSignal {
    WatchSignal::Refused { folder, cause }
}

pub(super) fn capture(folder: &Path, paths: &WatchPaths<'_>) -> Option<Capture> {
    let shape = read_regular::shape(folder);
    if matches!(shape, PathShape::Absent | PathShape::Regular) || folder.is_symlink() {
        return None;
    }
    let mut after = Capture { identity: identity(folder), ..Capture::default() };
    match members(folder) {
        Ok(names) => after.names = names,
        Err(state) if state == ABSENT && shape == PathShape::Directory => return None,
        Err(_) => after.unreadable = true,
    }
    for child in after.names.iter().filter_map(|name| followed(&folder.join(name), paths)) {
        after.children.insert(child.clone(), identity(&child));
    }
    Some(after)
}

fn followed(path: &Path, paths: &WatchPaths<'_>) -> Option<PathBuf> {
    if read_regular::shape(path) != PathShape::Directory || !admitted(path, paths) { return None; }
    if !path.is_symlink() { return Some(path.to_owned()); }
    link_target(path, plain_path::canonical(path, missing).ok()?, paths, |p| folder_entries(p).is_ok())
}

fn admitted(path: &Path, paths: &WatchPaths<'_>) -> bool {
    paths.roots.iter().any(|root| root == path) || paths.relative(path, false).is_some()
}

fn link_target(link: &Path, target: PathBuf, paths: &WatchPaths<'_>, listable: impl FnOnce(&Path) -> bool)
    -> Option<PathBuf> {
    (!link.starts_with(&target) && admitted(&target, paths) && listable(&target)).then_some(target)
}

fn identity(path: &Path) -> Identity {
    let Ok(metadata) = path.symlink_metadata() else { return Identity::default() };
    #[cfg(unix)]
    return (std::os::unix::fs::MetadataExt::ino(&metadata), metadata.created().ok());
    #[cfg(not(unix))]
    (0, metadata.created().ok())
}
