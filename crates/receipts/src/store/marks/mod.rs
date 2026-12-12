mod clear_dead_marks;
mod clear_mark;
mod dead_marks;
mod mark_start;
mod start_mark;
mod unfinished;

use super::{layout, remove_if_present, Store};
use dead_marks::dead_marks;
pub use start_mark::StartMark;

#[cfg(test)]
use super::{open_store};

#[cfg(test)]
#[path = "clear_dead_marks_tests.rs"]
mod clear_dead_marks_integration;
#[cfg(test)]
#[path = "clear_mark_tests.rs"]
mod clear_mark_integration;
#[cfg(test)]
#[path = "dead_marks_tests.rs"]
mod dead_marks_integration;
#[cfg(test)]
#[path = "mark_start_tests.rs"]
mod mark_start_integration;
#[cfg(test)]
mod start_mark_tests;
#[cfg(test)]
#[path = "unfinished_tests.rs"]
mod unfinished_integration;
