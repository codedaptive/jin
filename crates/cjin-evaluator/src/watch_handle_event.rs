use super::watch_record::WatchPaths;
use notify::{event::ModifyKind, Event, EventHandler, EventKind};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub(super) enum NativeEvent {
    Ignored,
    Lost,
    Paths { paths: Vec<PathBuf>, named: bool },
}

impl WatchPaths<'_> {
    pub(super) fn handle_event(&self, event: notify::Result<Event>) -> NativeEvent {
        let Ok(event) = event else { return NativeEvent::Lost };
        if event.need_rescan() {
            return if event.paths.is_empty() || event.paths.iter().any(|path| {
                self.roots.contains(path) || self.relative(path, false).is_some()
            }) {
                NativeEvent::Lost
            } else {
                NativeEvent::Ignored
            };
        }
        if event.kind.is_access() {
            return NativeEvent::Ignored;
        }
        let named = matches!(event.kind,
            EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)));
        NativeEvent::Paths { paths: event.paths, named }
    }
}

impl EventHandler for super::Changes {
    fn handle_event(&mut self, event: notify::Result<Event>) {
        let watch = WatchPaths { roots: std::slice::from_ref(&self.root), tracked: self.tracked.as_deref() };
        match watch.handle_event(event) {
            NativeEvent::Lost => self.lost.store(true, Ordering::SeqCst),
            NativeEvent::Ignored => {}
            NativeEvent::Paths { paths, named } => {
                let timed = watch.record(&paths, named, |path| self.marks.is_mark(path),
                    |path, rel| (rel, (self.change_time)(path)));
                self.record(timed, named);
                self.marks.arrive(&paths);
            }
        }
    }
}
