use super::failed_command;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn none_when_no_test_is_named() {
    assert_eq!(failed_command(&words("cargo test"), &[]), None);
}

#[test]
fn adds_the_separator_the_names_and_exact() {
    assert_eq!(
        failed_command(&words("cargo test --workspace"), &words("tests::a tests::b")),
        Some(words("cargo test --workspace -- tests::a tests::b --exact"))
    );
}

#[test]
fn works_for_nextest_the_same_way() {
    assert_eq!(
        failed_command(&words("cargo nextest run -p adder"), &words("tests::subtracts")),
        Some(words("cargo nextest run -p adder -- tests::subtracts --exact"))
    );
}

#[test]
fn keeps_words_already_after_the_separator() {
    assert_eq!(
        failed_command(&words("cargo test -- --test-threads=1"), &words("tests::a")),
        Some(words("cargo test -- --test-threads=1 tests::a --exact"))
    );
}

#[test]
fn does_not_add_exact_twice() {
    assert_eq!(
        failed_command(&words("cargo test -- --exact"), &words("tests::a")),
        Some(words("cargo test -- --exact tests::a"))
    );
}

#[test]
fn an_exact_before_the_separator_is_not_libtests_and_exact_is_still_added() {
    assert_eq!(
        failed_command(&words("cargo test --exact --"), &words("tests::a")),
        Some(words("cargo test --exact -- tests::a --exact"))
    );
}
