// codechi:test zut
use crate::WatchRoots;

const fn requires_sync<T: Sync + ?Sized>() {}

const _: () = requires_sync::<dyn WatchRoots>();
