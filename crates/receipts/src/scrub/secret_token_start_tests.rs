use super::secret_token_start;

#[test]
fn a_token_on_its_own_starts_at_zero() {
    assert_eq!(secret_token_start("ghp_16C7e42F292c6912E7710c838347Ae178B4a"), Some(0));
    assert_eq!(secret_token_start("AKIAIOSFODNN7EXAMPLE"), Some(0));
    assert_eq!(secret_token_start("eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2ln"), Some(0));
}

#[test]
fn a_token_after_equals_starts_after_it_whatever_the_name() {
    // `OPENAI=` is seven bytes.
    assert_eq!(secret_token_start("OPENAI=sk-proj-abcdefgh12345678"), Some(7));
}

#[test]
fn a_token_after_a_lone_colon_starts_after_it() {
    // `KEY:` is four bytes.
    assert_eq!(secret_token_start("KEY:ghp_16C7e42F292c6912E7710c838347Ae178B4a"), Some(4));
}

#[test]
fn a_later_separator_is_tried_when_the_first_value_is_no_token() {
    // `a=b:` is four bytes; the value after the `=` is `b:AKIA...`, no token.
    assert_eq!(secret_token_start("a=b:AKIAIOSFODNN7EXAMPLE"), Some(4));
}

#[test]
fn a_value_that_is_no_token_gives_none() {
    assert_eq!(secret_token_start("retries=3"), None);
    assert_eq!(secret_token_start("src/a.rs:3"), None);
    assert_eq!(secret_token_start("OPENAI=sk-learn"), None);
}

#[test]
fn a_double_colon_path_holds_no_token() {
    assert_eq!(secret_token_start("tests::auth::login_works"), None);
    assert_eq!(secret_token_start("a::ghp_16C7e42F292c6912E7710c838347Ae178B4a"), None);
}

#[test]
fn a_token_after_an_underscore_starts_after_it() {
    // `case_` is five bytes.
    assert_eq!(secret_token_start("case_sk-proj-abcdefgh12345678"), Some(5));
    assert_eq!(secret_token_start("assertion_failed_left_right"), None);
}

#[test]
fn each_well_known_prefix_and_near_miss_gives_its_start() {
    let rows: [(&str, &str, Option<usize>); 16] = [
        ("OpenAI-style key", "sk-proj-abcdefgh12345678", Some(0)),
        ("GitHub OAuth token", "gho_abcdefgh1234", Some(0)),
        ("GitHub server token", "ghs_abcdefgh1234", Some(0)),
        ("GitHub user token", "ghu_abcdefgh1234", Some(0)),
        ("GitHub fine-grained token", "github_pat_11ABCDEFG0123456789_abcdefghijk", Some(0)),
        ("Slack bot token", "xoxb-123456789012-abcdefghij", Some(0)),
        ("Slack user token", "xoxp-123456789012-abcdefghij", Some(0)),
        ("Slack app token", "xoxa-123456789012-abcdefghij", Some(0)),
        ("Google API key", "AIzaSyD-abcdefgh1234", Some(0)),
        ("GitLab token", "glpat-xxxxxxxxxxxxxxxxxxxx", Some(0)),
        ("too little after the prefix", "sk-learn", None),
        ("too little after the GitHub prefix", "ghp_x", None),
        ("a lower-case AWS id", "AKIAiosfodnn7example", None),
        ("a JWT header with no dots", "eyJhbGciOiJIUzI1NiJ9", None),
        // `case_` is five bytes.
        ("a Slack token after an underscore", "case_xoxb-123456789012-abcdefghij", Some(5)),
        ("an AWS id after an underscore", "case_AKIAIOSFODNN7EXAMPLE", Some(5)),
    ];
    for (case, core, expected) in rows {
        assert_eq!(secret_token_start(core), expected, "{case}: {core}");
    }
}
