//! `missing_tool`: the first tool a run needs that is not installed.

use super::reader::Reader;

/// The first name `found` says is not installed, in order: each of the check's `tools`, then `cargo` for the
/// cargo reader, then the `program` the run starts. `None` when all are found.
pub(crate) fn missing_tool(tools: &[String], reader: Reader, program: &str, found: impl Fn(&str) -> bool) -> Option<String> {
    let runner = (reader == Reader::Cargo).then_some("cargo");
    tools
        .iter()
        .map(String::as_str)
        .chain(runner)
        .chain([program])
        .find(|tool| !found(tool))
        .map(str::to_string)
}
