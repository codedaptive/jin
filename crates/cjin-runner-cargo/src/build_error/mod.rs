mod from_string;
mod from_str;
mod into_run_error;
mod into_listing_error;
#[cfg(test)]
mod build_error_tests;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum BuildError {
    Failed(String),
    Changed(String),
}
