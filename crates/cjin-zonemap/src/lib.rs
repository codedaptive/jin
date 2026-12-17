//! `cjin init`'s pure part (ruling 46): drafting one zone per build unit, measuring how far each zone reaches into
//! another from Ting's answers, and the report that tells a reader how to finish the map. Nothing here reads a file
//! or runs a command; the same input gives the same output.
mod advice;
mod beside;
mod draft;
mod examples;
mod reach;
mod report;
mod survey;
mod tables;
mod zone_code;

pub use advice::{advice, Advice};
pub use beside::{add_paths, placements, proposed_level, zones_used};
pub use draft::draft;
pub use reach::{reaches, Reach};
pub use report::report;
pub use survey::Survey;
pub use tables::zone_tables;
pub use zone_code::zone_code;
