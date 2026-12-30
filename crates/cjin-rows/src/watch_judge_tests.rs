use crate::{WatchJudge, Watcher};

const fn requires_watcher<T: Watcher + ?Sized>() {}

const _: () = requires_watcher::<dyn WatchJudge>();
