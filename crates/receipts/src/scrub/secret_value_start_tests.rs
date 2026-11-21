use super::secret_value_start;

#[test]
fn a_secret_name_with_equals_gives_the_value_start() {
    // `token=` is six bytes; the value starts at 6.
    assert_eq!(secret_value_start("token=abc"), Some(6));
}

#[test]
fn every_secret_word_counts_in_any_case() {
    for text in [
        "TOKEN=x",
        "my_secret=x",
        "Password=x",
        "PASSWD=x",
        "API_KEY=x",
        "apikey=x",
        "aws_access_key=x",
        "AuthHeader=x",
    ] {
        assert!(secret_value_start(text).is_some(), "{text}");
    }
}

#[test]
fn a_colon_separates_and_the_value_may_be_empty() {
    // `password:` is nine bytes; nothing follows it.
    assert_eq!(secret_value_start("password:"), Some(9));
}

#[test]
fn a_double_colon_is_a_path_not_an_assignment() {
    assert_eq!(secret_value_start("tests::auth::login_works"), None);
}

#[test]
fn a_name_without_a_secret_word_is_no_assignment() {
    assert_eq!(secret_value_start("retries=3"), None);
    assert_eq!(secret_value_start("https://example.com"), None);
}

#[test]
fn a_name_with_whitespace_is_no_assignment() {
    assert_eq!(secret_value_start("the token check: ok"), None);
}

#[test]
fn text_without_a_separator_is_no_assignment() {
    assert_eq!(secret_value_start("token"), None);
}
