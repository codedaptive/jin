//! build_id: which build this binary is (`this_build`), and how the build script names it (`build_id_at`): what git
//! says (`git_build_inputs`), the source folders (`source_dirs`), files as hashed bytes (`files_bytes`) and the rule
//! (`build_id_of`). All but `this_build` are shared with `build.rs` through `#[path]`.
mod build_id_at;
mod build_id_of;
mod files_bytes;
mod git_build_inputs;
mod source_dirs;
mod this_build;

pub use build_id_at::build_id_at;
pub use this_build::this_build;

// build_id_at's parts, reached by it as `super::` here and in build.rs alike.
use build_id_of::build_id_of;
use files_bytes::files_bytes;
use git_build_inputs::git_build_inputs;
use source_dirs::source_dirs;

// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "build_id_at_tests.rs"]
mod build_id_at_integration;
#[cfg(test)]
mod build_id_of_tests;
// It reads real files, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "files_bytes_tests.rs"]
mod files_bytes_integration;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "git_build_inputs_tests.rs"]
mod git_build_inputs_integration;
// It reads real files, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "source_dirs_tests.rs"]
mod source_dirs_integration;
#[cfg(test)]
mod this_build_tests;
