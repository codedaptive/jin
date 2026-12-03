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
fn a_run_of_32_mixed_characters_looks_secret_and_31_does_not() {
    // 32 characters: a1 sixteen times.
    assert!(looks_secret("a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1"));
    // 31 characters.
    assert!(!looks_secret("a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a"));
}

#[test]
fn a_long_run_of_letters_alone_or_digits_alone_does_not() {
    assert!(!looks_secret("abcdefghijabcdefghijabcdefghijabcdefghij"));
    assert!(!looks_secret("1234567890123456789012345678901234567890"));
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
fn a_long_hex_or_base64_run_looks_secret() {
    for word in [
        // 40 hex characters: a SHA-1.
        "da39a3ee5e6b4b0d3255bfef95601890afd80709",
        // 42 base64 characters, mixed case with `+`, `/` and `=`.
        "U2VjcmV0S2V5+Zm9v/YmFyQmF6MTIzNDU2Nzg5MA==",
    ] {
        assert!(looks_secret(word), "{word}");
    }
}

#[test]
fn a_snake_case_run_of_short_segments_does_not_look_secret() {
    assert!(!looks_secret("launchers_tests::the_table_holds_the_seven_launchers_of_spec_s10_in_order"));
    // The accepted limit: an all-lowercase key with underscores whose segments are all shorter than 16 characters
    // (41 characters, segments of 10 and 8) reads as an identifier and is kept.
    assert!(!looks_secret("a1b2c3d4e5_f6a7b8c9d0_e1f2a3b4c5_d6e7f8a9"));
    // One segment of 16 or more characters is taken for a key: the 40 hex characters after `case_`.
    assert!(looks_secret("case_da39a3ee5e6b4b0d3255bfef95601890afd80709"));
}
