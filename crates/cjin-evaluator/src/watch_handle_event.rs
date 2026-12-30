use notify::{event::ModifyKind, Event, EventHandler, EventKind};
use read_regular::PathShape;
use std::sync::atomic::Ordering;

impl EventHandler for super::Changes {
    fn handle_event(&mut self, event: notify::Result<Event>) {
        match event {
            Ok(event) if event.need_rescan() => {
                if event.paths.is_empty() || event.paths.iter().any(|path| super::relevant(&self.root, path, self.tracked.as_deref(), false).is_some() || path == &self.root) {
                    self.lost.store(true, Ordering::SeqCst)
                }
            }
            Ok(event) if !event.kind.is_access() => {
                let name_event = matches!(event.kind,
                    EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)));
                let timed = event.paths.iter()
                    .filter(|path| !self.marks.is_mark(path))
                    .filter(|path| name_event|| read_regular::shape(path) != PathShape::Directory)
                    .filter_map(|path| {
                        let rel = super::relevant(&self.root, path, self.tracked.as_deref(), true)?;
                        Some((rel, (self.change_time)(path)))
                    })
                    .collect();
                self.record(timed, name_event);
                self.marks.arrive(&event.paths);
            }
            Ok(_) => {}
            Err(_) => self.lost.store(true, Ordering::SeqCst),
        }
    }
}
