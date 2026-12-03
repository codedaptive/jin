use super::option_error::option_error;
use super::UsageError;

fn usage(what: &str, fix: &str) -> UsageError {
    UsageError { what: what.to_string(), fix: fix.to_string() }
}

#[test]
fn an_option_not_in_this_build_is_named_with_its_fix() {
    assert_eq!(option_error("--max-age", "run"), usage("--max-age is not in this build of ccjin", "run without --max-age"));
    assert_eq!(option_error("--tests", "run"), usage("unknown option --tests for ccjin run", "ccjin help"));
    assert_eq!(option_error("--here", "show"), usage("unknown option --here for ccjin show", "ccjin help"));
}

#[test]
fn an_option_not_in_this_build_drops_its_inline_value() {
    assert_eq!(option_error("--max-age=1h", "run"), usage("--max-age is not in this build of ccjin", "run without --max-age"));
}

#[test]
fn any_other_option_is_unknown_for_the_verb_as_typed() {
    assert_eq!(option_error("--json=yes", "checks"), usage("unknown option --json=yes for ccjin checks", "ccjin help"));
    assert_eq!(option_error("--reachable", "run"), usage("unknown option --reachable for ccjin run", "ccjin help"));
    assert_eq!(option_error("--trust", "status"), usage("unknown option --trust for ccjin status", "ccjin help"));
    assert_eq!(option_error("--signed", "proven"), usage("unknown option --signed for ccjin proven", "ccjin help"));
}
