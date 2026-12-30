// codechi:test zut
use super::{table_source, with_table_watch};
use cjin_evaluator::WatchAliases;
use cjin_rows::{WatchMode, WatchRoots};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

struct Roots;

impl WatchRoots for Roots {
    fn watch_roots(&self, _: &[String], _: &dyn Fn() -> bool) -> Vec<PathBuf> {
        vec![PathBuf::from("/supplied")]
    }

    fn listing_links(&self, _: &str, _: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)> {
        Vec::new()
    }
}

#[test]
fn only_the_table_modes_hand_core_a_table_watch_in_their_own_mode() {
    let top = Path::new("/synthetic");
    let tracked = BTreeSet::new();
    for (mode, expected) in [
        (WatchMode::Off, None),
        (WatchMode::Legacy, None),
        (WatchMode::Files, Some(WatchMode::Files)),
        (WatchMode::Directories, Some(WatchMode::Directories)),
    ] {
        let handed = with_table_watch(mode, (top, &tracked, top), (&Roots, WatchAliases::default()), |table| {
            table.map(|table| (table.judge.mode(), table.roots.watch_roots(&[], &|| true)))
        });
        assert_eq!(handed, expected.map(|mode| (mode, vec![PathBuf::from("/supplied")])), "{mode:?}");
    }
}

#[test]
fn each_table_mode_selects_its_own_event_source() {
    let tracked = BTreeSet::new();
    for (mode, prefix) in [
        (WatchMode::Files, "files watcher "),
        (WatchMode::Directories, "directories watcher "),
    ] {
        let cause = table_source(mode, &tracked)
            .and_then(|source| source.start(WatchMode::Off, &[PathBuf::from("/synthetic")]).err())
            .map(|refused| refused.cause);
        assert!(cause.as_deref().is_some_and(|cause| cause.starts_with(prefix)), "{mode:?}: {cause:?}");
    }
}
