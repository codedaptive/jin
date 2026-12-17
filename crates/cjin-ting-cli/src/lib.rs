//! Queries a repository's index with the ccting program.

mod catch_up;
mod cli_ting;
mod from_env;
mod named;
mod new;
mod parse_grep;
mod parse_query;
mod parse_reach;
mod parse_tests;
mod run;

pub use catch_up::CATCH_UP;
pub use cli_ting::{path_globs, CliTing};
pub use named::named_filters;
pub use parse_reach::parse_reach;
pub use parse_tests::parse_tests;
