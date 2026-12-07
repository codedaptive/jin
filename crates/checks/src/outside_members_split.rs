//! The test-only home of `outside_members`' split test files, declared from `outside_members.rs` behind
//! `#[cfg(test)]`. Kept out of `outside_members.rs` so that file stays within 150 lines.

#[path = "outside_members_command_tests.rs"]
mod outside_members_command_tests;
#[path = "outside_members_manifest_path_tests.rs"]
mod outside_members_manifest_path_tests;
#[path = "outside_members_members_tests.rs"]
mod outside_members_members_tests;
#[path = "outside_members_names_tests.rs"]
mod outside_members_names_tests;
#[path = "outside_members_no_workspace_tests.rs"]
mod outside_members_no_workspace_tests;
#[path = "outside_members_outside_reads_tests.rs"]
mod outside_members_outside_reads_tests;
#[path = "outside_members_select_tests.rs"]
mod outside_members_select_tests;
