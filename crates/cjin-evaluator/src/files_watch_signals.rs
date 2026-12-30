use super::native_event::NativeEvent;
use super::watch_paths::WatchPaths;
use cjin_rows::WatchSignal;
use notify::Event;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

pub(super) fn signals(
    event: notify::Result<Event>, since: Instant, roots: &[PathBuf], tracked: &BTreeSet<String>,
) -> Vec<WatchSignal> {
    let watch = WatchPaths { roots, tracked: Some(tracked) };
    match watch.handle_event(event) {
        NativeEvent::Lost => vec![WatchSignal::Lost { since, folder: None }],
        NativeEvent::Ignored => Vec::new(),
        NativeEvent::Paths { paths, named } => watch.record(&paths, named, |_| false, |path, _| {
            if named { WatchSignal::Named(path.into()) } else { WatchSignal::Written(path.into()) }
        }),
    }
}

#[cfg(test)]
#[path = "files_watch_signals_tests.rs"]
mod files_watch_signals_tests;
