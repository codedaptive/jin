pub(crate) struct Launches<'a, R> {
    inner: R,
    launch: Option<&'a (dyn Fn() + Sync)>,
}

#[path = "launches_new.rs"]
mod new;
#[path = "launches_inner.rs"]
mod inner;
#[path = "launches_with_launch.rs"]
mod with_launch;
#[path = "launches_map.rs"]
mod map;
#[path = "launches_launching.rs"]
mod launching;
