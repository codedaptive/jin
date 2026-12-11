use super::looks_secret;

#[test]
fn well_known_token_prefixes_look_secret() {
    for word in [
        "ghp_16C7e42F292c6912E7710c838347Ae178B4a",
        "gho_abcdefgh1234",
        "ghs_abcdefgh1234",
        "ghu_abcdefgh1234",
        "github_pat_11ABCDEFG0123456789_abcdefghijk",
        "sk-proj-abcdefgh12345678",
        "xoxb-123456789012-abcdefghij",
        "xoxp-123456789012-abcdefghij",
        "xoxa-123456789012-abcdefghij",
        "AIzaSyD-abcdefgh1234",
        "glpat-xxxxxxxxxxxxxxxxxxxx",
    ] {
        assert!(looks_secret(word), "{word}");
    }
}

#[test]
fn a_token_in_quotes_and_a_comma_still_looks_secret() {
    assert!(looks_secret("\"ghp_16C7e42F292c6912E7710c838347Ae178B4a\","));
}

#[test]
fn a_prefix_with_little_after_it_is_a_plain_word() {
    assert!(!looks_secret("sk-learn"));
    assert!(!looks_secret("ghp_x"));
}

#[test]
fn an_aws_key_id_looks_secret_and_a_lower_case_one_does_not() {
    assert!(looks_secret("AKIAIOSFODNN7EXAMPLE"));
    assert!(!looks_secret("AKIAiosfodnn7example"));
}

#[test]
fn a_jwt_looks_secret_and_its_header_alone_does_not() {
    assert!(looks_secret("eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2ln"));
    assert!(!looks_secret("eyJhbGciOiJIUzI1NiJ9"));
}

#[test]
fn a_pem_private_key_marker_looks_secret_and_a_public_one_does_not() {
    assert!(looks_secret("-----BEGIN RSA PRIVATE KEY-----"));
    assert!(!looks_secret("-----BEGIN PUBLIC KEY-----"));
}

#[test]
fn a_secret_name_with_a_value_looks_secret() {
    assert!(looks_secret("token=abc"));
    assert!(looks_secret("Password=hunter2"));
    assert!(looks_secret("API_KEY: x"));
}

#[test]
fn a_secret_name_with_no_value_does_not() {
    assert!(!looks_secret("password:"));
    assert!(!looks_secret("token"));
}

#[test]
fn a_rust_test_path_through_auth_is_not_an_assignment() {
    assert!(!looks_secret("tests::auth::login_works"));
}

#[test]
fn plain_words_do_not_look_secret() {
    for word in ["assertion_failed_left_right", "hello", "cargo", "src/a.rs:3", "left", "=="] {
        assert!(!looks_secret(word), "{word}");
    }
}

#[test]
fn a_token_as_the_value_of_any_name_looks_secret() {
    assert!(looks_secret("OPENAI=sk-proj-abcdefgh12345678"));
    assert!(looks_secret("KEY:ghp_16C7e42F292c6912E7710c838347Ae178B4a"));
    assert!(looks_secret("\"AWS=AKIAIOSFODNN7EXAMPLE\","));
}

#[test]
fn a_plain_value_of_a_plain_name_does_not() {
    assert!(!looks_secret("OPENAI=sk-learn"));
    assert!(!looks_secret("retries=3"));
}

#[test]
fn a_token_after_an_underscore_looks_secret() {
    for word in [
        "case_ghp_16C7e42F292c6912E7710c838347Ae178B4a",
        "case_sk-proj-abcdefgh12345678",
        "case_xoxb-123456789012-abcdefghij",
        "case_AKIAIOSFODNN7EXAMPLE",
    ] {
        assert!(looks_secret(word), "{word}");
    }
}

#[test]
fn a_long_mixed_run_among_punctuation_is_judged_on_its_own() {
    let rows: [(&str, &str, bool); 2] = [
        ("a sha-1 in quotes and a comma", "\"da39a3ee5e6b4b0d3255bfef95601890afd80709\",", true),
        (
            "a snake_case test path",
            "launchers_tests::the_table_holds_the_seven_launchers_of_spec_s10_in_order",
            false,
        ),
    ];
    for (case, word, expected) in rows {
        assert_eq!(looks_secret(word), expected, "{case}: {word}");
    }
}
