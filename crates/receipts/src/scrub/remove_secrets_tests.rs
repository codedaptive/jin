use super::remove_secrets;

#[test]
fn a_github_token_is_removed_and_the_words_around_it_kept() {
    assert_eq!(
        remove_secrets("token ghp_16C7e42F292c6912E7710c838347Ae178B4a was rejected"),
        "token [removed] was rejected"
    );
}

#[test]
fn quotes_and_commas_around_a_token_are_kept() {
    assert_eq!(
        remove_secrets("{\"key\": \"ghp_16C7e42F292c6912E7710c838347Ae178B4a\", \"n\": 1}"),
        "{\"key\": \"[removed]\", \"n\": 1}"
    );
}

#[test]
fn a_full_stop_after_a_jwt_is_kept() {
    assert_eq!(
        remove_secrets("bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2ln."),
        "bearer [removed].[removed].[removed]."
    );
}

#[test]
fn a_secret_looking_run_inside_a_longer_word_goes_alone() {
    let rows: [(&str, &str, &str); 1] = [(
        "a long run in one line of json",
        "{\"verb\":\"reproduce\",\"path\":\"validation/jin/unit/fa7096d2931044aa.json\"}",
        "{\"verb\":\"reproduce\",\"path\":\"[removed].json\"}",
    )];
    for (case, text, expected) in rows {
        assert_eq!(remove_secrets(text), expected, "{case}");
    }
}

#[test]
fn the_value_of_a_secret_assignment_is_removed_and_its_name_kept() {
    assert_eq!(remove_secrets("login password=hunter2 next"), "login password=[removed] next");
}

#[test]
fn the_value_after_a_secret_name_and_colon_is_removed() {
    assert_eq!(remove_secrets("password: hunter2 next"), "password: [removed] next");
    assert_eq!(remove_secrets("api_key: \"abc\" next"), "api_key: \"[removed]\" next");
}

#[test]
fn the_value_after_a_lone_quote_is_removed() {
    assert_eq!(remove_secrets("password: \" hunter2\" next"), "password: \" [removed]\" next");
}

#[test]
fn a_pem_private_key_block_is_removed_whole() {
    let text = "before\n-----BEGIN RSA PRIVATE KEY-----\nMIIEvQIBADANBg\nabc\n-----END RSA PRIVATE KEY-----\nafter";
    assert_eq!(remove_secrets(text), "before\n[removed]\nafter");
}

#[test]
fn a_private_key_block_with_no_end_is_removed_to_the_end() {
    assert_eq!(remove_secrets("x -----BEGIN EC PRIVATE KEY-----\nabc\ndef"), "x [removed]");
}

#[test]
fn a_public_key_block_is_kept() {
    let text = "-----BEGIN PUBLIC KEY-----\nabc\n-----END PUBLIC KEY-----";
    assert_eq!(remove_secrets(text), text);
}

#[test]
fn plain_test_output_is_unchanged() {
    let text = "assertion failed: left == right\n  left: 1\n right: 2 at src/a.rs:3 assertion_failed_left_right";
    assert_eq!(remove_secrets(text), text);
}

#[test]
fn whitespace_is_kept_exactly() {
    assert_eq!(remove_secrets("a  b\n\tc "), "a  b\n\tc ");
}

#[test]
fn empty_text_stays_empty() {
    assert_eq!(remove_secrets(""), "");
}

#[test]
fn a_token_after_equals_is_removed_and_the_name_kept() {
    assert_eq!(remove_secrets("env OPENAI=sk-proj-abcdefgh12345678 set"), "env OPENAI=[removed] set");
}

#[test]
fn a_token_after_a_lone_colon_is_removed_and_the_name_kept() {
    assert_eq!(remove_secrets("KEY:ghp_16C7e42F292c6912E7710c838347Ae178B4a,"), "KEY:[removed],");
}

#[test]
fn a_rust_test_path_through_auth_is_kept() {
    assert_eq!(remove_secrets("test tests::auth::login_works ... ok"), "test tests::auth::login_works ... ok");
}
