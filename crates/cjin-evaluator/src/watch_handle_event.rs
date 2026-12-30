use super::native_event::NativeEvent;
use super::watch_paths::WatchPaths;
use notify::{Event, EventHandler};
use std::sync::atomic::Ordering;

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
