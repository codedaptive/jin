//! Text handling shared by the runners' readers.

mod strip_colour;
mod summed_seconds;

#[cfg(test)]
mod strip_colour_tests;
#[cfg(test)]
mod summed_seconds_tests;

pub use strip_colour::strip_colour;
pub(crate) use summed_seconds::summed_seconds;
