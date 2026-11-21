//! `pinning_files_for`: the files that pin a runner's toolchain and dependencies (spec s8, s10 duty 1).

use super::reader_named::reader_named;

/// The repository-relative pinning files of the registered runner named `runner`, which go into every cover kind;
/// empty for `None` or a name no runner has.
pub fn pinning_files_for(runner: Option<&str>) -> &'static [&'static str] {
    runner
        .and_then(reader_named)
        .and_then(|reader| reader.runner())
        .map_or(&[], |runner| runner.pinning_files)
}
