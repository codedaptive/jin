//! `cjin init`'s pure part (ruling 46): drafting one zone per build unit, measuring how far each zone reaches into
//! another from Ting's answers, and the report that tells a reader how to finish the map. Nothing here reads a file
//! or runs a command; the same input gives the same output.
mod advice;
mod beside;
mod draft;
mod examples;
mod is_test;
mod names;
#[cfg(test)]
mod names_tests;
mod proposed_level;
#[cfg(test)]
mod proposed_level_tests;
mod reach;
mod report;
mod survey;
mod tables;
mod target_zones;
#[cfg(test)]
mod target_zones_tests;

pub use advice::{advice, Advice};
pub use names::names;
pub use beside::{add_paths, placements, zones_used};
pub use draft::draft;
pub use proposed_level::proposed_level;
pub use reach::{reaches, Reach};
pub use report::report;
pub use survey::Survey;
pub use tables::zone_tables;
pub use target_zones::target_zones;
