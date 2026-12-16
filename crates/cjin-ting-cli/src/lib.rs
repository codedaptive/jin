//! Queries a repository's index with the ccting program.

mod cli_ting;
mod from_env;
mod new;
mod parse_grep;
mod parse_query;
mod parse_reach;
mod parse_tests;
mod run;

pub use cli_ting::CliTing;
pub use parse_reach::parse_reach;
pub use parse_tests::parse_tests;
