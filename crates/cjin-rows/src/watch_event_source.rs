use crate::{CannotWatch, WatchEvent, WatchMode};
use std::path::PathBuf;
use std::time::Instant;

pub trait WatchEventSource: Sync {
    fn start(&self, mode: WatchMode, roots: &[PathBuf]) -> Result<(), CannotWatch>;
    fn try_next(&self, deadline: Instant) -> Option<WatchEvent>;
    fn next_until(&self, deadline: Instant) -> Option<WatchEvent>;
}
