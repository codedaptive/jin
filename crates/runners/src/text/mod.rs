//! Text clean-up shared by the runners' readers.

mod strip_colour;

#[cfg(test)]
mod strip_colour_tests;

pub use strip_colour::strip_colour;
