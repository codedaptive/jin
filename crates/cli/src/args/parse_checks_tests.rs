use super::parse_checks::parse_checks;
use super::ChecksArgs;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn json_twice_is_still_json() {
    assert_eq!(parse_checks(&strings(&["--json", "--json"])), Ok(ChecksArgs { json: true }));
}

#[test]
fn a_word_after_json_is_refused() {
    let err = parse_checks(&strings(&["--json", "all"])).map_err(|e| (e.what, e.fix));
    assert_eq!(err, Err(("ccjin checks takes no argument".to_string(), "ccjin checks".to_string())));
}

#[test]
fn an_unknown_option_is_named() {
    let err = parse_checks(&strings(&["--sealed"])).map_err(|e| (e.what, e.fix));
    assert_eq!(err, Err(("unknown option --sealed for ccjin checks".to_string(), "ccjin help".to_string())));
}
