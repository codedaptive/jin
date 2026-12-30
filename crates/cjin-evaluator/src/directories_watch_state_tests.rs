use super::{Capture, DirectoriesWatchState};
use crate::watch::directories_watch_source::directories_watch_backend::DirectoryHint;
use cjin_rows::{CannotWatch, WatchSignal, UNREADABLE};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

type World = BTreeMap<PathBuf, Capture>;
type Ran = (Vec<WatchSignal>, Vec<PathBuf>, Vec<PathBuf>);

fn folder(id: u64, names: &[&str], children: &[(&str, u64)]) -> Capture {
    Capture {
        identity: (id, None),
        names: names.iter().map(|name| name.to_string()).collect(),
        unreadable: false,
        children: children.iter().map(|(path, id)| (PathBuf::from(path), (*id, None))).collect(),
    }
}

fn unreadable(id: u64) -> Capture {
    Capture { identity: (id, None), unreadable: true, ..Capture::default() }
}

fn named(path: &str, names: &[&str]) -> WatchSignal {
    let names = names.iter().map(|name| name.to_string()).collect::<BTreeSet<_>>();
    WatchSignal::Folder { folder: path.into(), names: Ok(names) }
}

fn failed(path: &str) -> WatchSignal {
    WatchSignal::Folder { folder: path.into(), names: Err(UNREADABLE.to_owned()) }
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn denied(folder: &Path) -> CannotWatch {
    CannotWatch { folder: folder.into(), cause: "watch limit".into() }
}

fn refusal(folder: &str) -> WatchSignal {
    WatchSignal::Refused { folder: folder.into(), cause: "watch limit".into() }
}

fn take(state: &mut DirectoriesWatchState, world: &World, hint: DirectoryHint, refused: &str) -> Ran {
    let (mut unwatched, mut registered) = (Vec::new(), Vec::new());
    let signals = state.take(hint, Instant::now(), &mut |removed, added| {
        unwatched.extend_from_slice(removed);
        registered.extend_from_slice(added);
        added.iter().filter(|path| **path == Path::new(refused)).map(|path| denied(path)).collect()
    }, &mut |path| world.get(path).cloned());
    (signals, unwatched, registered)
}

fn hinted(path: &str) -> DirectoryHint {
    DirectoryHint::Folders(vec![path.into()])
}

fn started() -> (DirectoriesWatchState, World) {
    let world = World::from([
        ("/r".into(), folder(1, &["a"], &[("/r/a", 2)])),
        ("/r/a".into(), folder(2, &["back"], &[("/r", 1)])),
    ]);
    let mut state = DirectoriesWatchState::default();
    let mut registered = Vec::new();
    state.start(&paths(&["/r"]), &mut |_, added| {
        registered.extend_from_slice(added);
        Vec::new()
    }, &mut |path| world.get(path).cloned());
    assert_eq!(registered, paths(&["/r", "/r/a"]));
    (state, world)
}

#[test]
fn only_a_name_change_is_reported_and_held_folders_stay_registered() {
    let (mut state, mut world) = started();
    assert_eq!(take(&mut state, &world, hinted("/r"), ""), (vec![], vec![], vec![]));
    world.insert("/r/a".into(), folder(2, &["back", "new"], &[("/r", 1)]));
    let signals = vec![named("/r/a", &["back", "new"])];
    assert_eq!(take(&mut state, &world, hinted("/r/a"), ""), (signals, vec![], vec![]));
}

#[test]
fn a_read_error_is_reported_unreadable_and_removes_no_child() {
    let (mut state, mut world) = started();
    world.insert("/r".into(), unreadable(1));
    assert_eq!(take(&mut state, &world, hinted("/r"), ""), (vec![failed("/r")], vec![], vec![]));
    world.insert("/r/a".into(), folder(2, &[], &[]));
    assert_eq!(take(&mut state, &world, hinted("/r/a"), "").0, [named("/r/a", &[])]);
}

#[test]
fn a_removed_folder_leaves_the_registration_set() {
    let (mut state, mut world) = started();
    world.remove(Path::new("/r/a"));
    world.insert("/r".into(), folder(1, &[], &[]));
    let signals = vec![named("/r", &[]), named("/r/a", &[])];
    assert_eq!(take(&mut state, &world, hinted("/r"), ""), (signals, paths(&["/r/a"]), vec![]));
    assert_eq!(take(&mut state, &world, hinted("/r/a"), ""), (vec![], vec![], vec![]));
}

#[test]
fn a_folder_the_walk_no_longer_reaches_is_unwatched() {
    let (mut state, mut world) = started();
    world.insert("/r".into(), folder(1, &["a"], &[]));
    assert_eq!(take(&mut state, &world, hinted("/r"), ""), (vec![], paths(&["/r/a"]), vec![]));
}

#[test]
fn only_a_replaced_folder_is_registered_again() {
    let (mut state, mut world) = started();
    world.insert("/r".into(), folder(1, &["a"], &[("/r/a", 3)]));
    world.insert("/r/a".into(), folder(3, &["back"], &[("/r", 1)]));
    let ran = take(&mut state, &world, hinted("/r"), "");
    assert_eq!(ran, (vec![], paths(&["/r/a"]), paths(&["/r/a"])));
    let (mut state, _) = started();
    assert_eq!(take(&mut state, &world, hinted("/r"), "/r/a").0, [refusal("/r/a")]);
}

#[test]
fn a_refused_registration_is_reported_even_when_the_folder_has_gone() {
    let cases = [
        (Some(folder(4, &["file"], &[])), Some(named("/r/b", &["file"]))),
        (Some(unreadable(4)), Some(failed("/r/b"))),
        (None, None),
    ];
    for (found, listed) in cases {
        let (mut state, mut world) = started();
        world.insert("/r".into(), folder(1, &["a", "b"], &[("/r/a", 2), ("/r/b", 4)]));
        world.extend(found.map(|found| (PathBuf::from("/r/b"), found)));
        let signals = take(&mut state, &world, hinted("/r"), "/r/b").0;
        let expected = [Some(named("/r", &["a", "b"])), listed, Some(refusal("/r/b"))];
        assert_eq!(signals, expected.into_iter().flatten().collect::<Vec<_>>());
    }
}

#[test]
fn loss_hints_preserve_the_folder_scope() {
    let (mut state, world) = started();
    for folder in [None, Some(PathBuf::from("/r/a"))] {
        let lost = take(&mut state, &world, DirectoryHint::Lost(folder.clone()), "").0;
        assert!(matches!(lost.as_slice(), [WatchSignal::Lost { folder: scope, .. }] if *scope == folder));
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn refusal_hint_preserves_the_folder_and_cause() {
    let (mut state, world) = started();
    assert_eq!(
        take(&mut state, &world, DirectoryHint::Refused(denied(Path::new("/r/a"))), "").0,
        [refusal("/r/a")]
    );
}

#[test]
fn a_directory_link_cannot_expand_the_start_roots_or_restore_an_unlistable_target() {
    use super::link_target;
    let roots = paths(&["/repo", "/repo-extra"]);
    let link = Path::new("/repo/alias");
    let target = &roots[1];
    let mut watch = super::WatchPaths { roots: &roots[..1], tracked: None };
    assert_eq!(link_target(link, target.clone(), &watch, |_| panic!("probed an external root")), None);
    watch.roots = &roots;
    assert_eq!(link_target(link, target.clone(), &watch, |_| false), None);
    assert_eq!(link_target(link, target.clone(), &watch, |p| p == target), Some(target.clone()));
}
