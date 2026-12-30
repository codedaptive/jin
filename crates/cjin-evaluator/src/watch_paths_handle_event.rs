use super::native_event::NativeEvent;
use notify::{event::ModifyKind, Event, EventKind};

impl super::watch_paths::WatchPaths<'_> {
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
