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

#[test]
fn runs_failing_rstest_rows_by_their_full_paths() {
    assert_eq!(
        failed_command(&words("cargo test"), &words("tests::adds::case_1 tests::adds::case_2_negative")),
        Some(words("cargo test -- tests::adds::case_1 tests::adds::case_2_negative --exact"))
    );
}

#[test]
fn row_case_1_alone_is_exact_so_case_10_and_the_parent_do_not_run() {
    let command = failed_command(&words("cargo test"), &words("tests::adds::case_1")).unwrap();
    assert_eq!(command, words("cargo test -- tests::adds::case_1 --exact"));
    assert!(!command.iter().any(|word| word == "tests::adds::case_10" || word == "tests::adds"));
}

#[test]
fn nextest_runs_test_case_and_matrix_rows_exactly() {
    assert_eq!(
        failed_command(
            &words("cargo nextest run"),
            &words("tests::multiplies::two_times_three_is_six tests::matrix::x_1_1::y_2_4")
        ),
        Some(words(
            "cargo nextest run -- tests::multiplies::two_times_three_is_six tests::matrix::x_1_1::y_2_4 --exact"
        ))
    );
}

#[test]
fn row_run_keeps_test_threads_then_paths_then_exact() {
    assert_eq!(
        failed_command(&words("cargo test -- --test-threads=1"), &words("tests::adds::case_1 tests::adds::case_10")),
        Some(words("cargo test -- --test-threads=1 tests::adds::case_1 tests::adds::case_10 --exact"))
    );
}

#[test]
fn narrows_only_a_run_that_starts_cargo() {
    let rows: &[(&str, Option<&str>)] = &[
        ("make test", None),
        ("just test", None),
        ("cargo +nightly test", Some("cargo +nightly test -- tests::a --exact")),
        ("rustup run stable cargo test", Some("rustup run stable cargo test -- tests::a --exact")),
        ("env RUST_BACKTRACE=1 cargo test", Some("env RUST_BACKTRACE=1 cargo test -- tests::a --exact")),
        ("/home/u/.cargo/bin/cargo test", Some("/home/u/.cargo/bin/cargo test -- tests::a --exact")),
        ("env make cargo test", None),
    ];
    for (run, expected) in rows {
        assert_eq!(failed_command(&words(run), &words("tests::a")), expected.map(words), "{run}");
    }
}
