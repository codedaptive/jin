use super::{Proving, Unwired, Wired};
use crate::args::RunArgs;
use std::path::Path;

// A folder that does not exist: run must answer without reading it.
const NOWHERE: &str = "/nonexistent/tensile-wired-test";

#[test]
fn run_answers_as_unwired_for_checks_and_adhoc_alike() {
    let args = RunArgs::default();
    assert_eq!(Wired.run(Path::new(NOWHERE), &args), Unwired.run(Path::new(NOWHERE), &args));
    let adhoc = RunArgs { adhoc: Some(vec!["make".to_string(), "test".to_string()]), ..Default::default() };
    assert_eq!(Wired.run(Path::new(NOWHERE), &adhoc), Unwired.run(Path::new(NOWHERE), &adhoc));
}
