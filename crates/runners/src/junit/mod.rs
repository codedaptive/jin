//! The junit runner (spec s10): its place in the seam (`RUNNER`), its reading of a JUnit XML results file as it
//! streams, one token at a time, and the outcome of a run whose results are that file. The XML reader is a small
//! well-formedness reader written here, enough for results files. A results file names each skipped test by its
//! `<skipped>` child.

mod close_index;
mod decode_entities;
mod is_xml_name;
mod junit_read;
mod junit_verdict;
mod open_tag;
mod read_as_text;
mod read_junit;
mod read_times;
mod read_token;
mod scan_attribute;
mod scan_open_tag;
mod runner;
mod skip_space;
mod testcase_entry;
mod xml_event;
mod xml_events;

#[cfg(test)]
mod close_index_tests;
#[cfg(test)]
mod decode_entities_tests;
#[cfg(test)]
mod is_xml_name_tests;
#[cfg(test)]
mod junit_verdict_tests;
#[cfg(test)]
mod read_as_text_tests;
#[cfg(test)]
mod read_junit_tests;
#[cfg(test)]
mod read_times_tests;
#[cfg(test)]
mod scan_attribute_tests;
#[cfg(test)]
mod scan_open_tag_tests;
#[cfg(test)]
mod skip_space_tests;
#[cfg(test)]
mod testcase_entry_tests;
#[cfg(test)]
mod xml_events_tests;

pub use junit_verdict::junit_verdict;
pub(crate) use read_as_text::read_as_text;
pub use read_junit::read_junit;
pub(crate) use runner::RUNNER;
