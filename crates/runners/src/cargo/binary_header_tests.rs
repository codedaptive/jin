use super::binary_header::binary_header;

fn some(text: &str) -> Option<String> {
    Some(text.to_string())
}

#[test]
fn a_cargo_running_line_gives_the_binarys_file_and_its_source() {
    assert_eq!(
        binary_header("     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c4d5e6f7a8b)"),
        some("adder-1a2b3c4d5e6f7a8b unittests src/lib.rs")
    );
    assert_eq!(
        binary_header("     Running tests/api.rs (target/debug/deps/api-4d5e6f)"),
        some("api-4d5e6f tests/api.rs")
    );
}

#[test]
fn different_hashes_are_different_binaries() {
    let first = binary_header("Running tests/api.rs (target/debug/deps/api-0a1b2c3d)");
    let second = binary_header("Running tests/api.rs (target/debug/deps/api-9f8e7d6c)");
    assert_eq!(first, some("api-0a1b2c3d tests/api.rs"));
    assert_eq!(second, some("api-9f8e7d6c tests/api.rs"));
}

#[test]
fn the_target_folder_is_dropped() {
    assert_eq!(
        binary_header("Running unittests src/lib.rs (/home/a/repo/target/debug/deps/adder-1a2b3c)"),
        some("adder-1a2b3c unittests src/lib.rs")
    );
}

#[test]
fn a_windows_path_and_exe_are_dropped() {
    assert_eq!(
        binary_header(r"Running unittests src\lib.rs (target\debug\deps\adder-1a2b3c.exe)"),
        some(r"adder-1a2b3c unittests src\lib.rs")
    );
}

#[test]
fn a_doc_tests_line_gives_itself() {
    assert_eq!(binary_header("   Doc-tests adder"), some("Doc-tests adder"));
}

#[test]
fn a_nextest_output_block_gives_its_binary_id() {
    let rows = [
        ("plain stdout", "--- STDOUT:              adder tests::subtracts ---", some("adder")),
        ("plain stderr", "--- STDERR:              adder::api tests::parse ---", some("adder::api")),
        ("retry stdout", "--- TRY 1 STDOUT:        k tests::flaky ---", some("k")),
        ("retry stderr", "--- TRY 12 STDERR:       adder::api tests::parse ---", some("adder::api")),
        ("retry with no number", "--- TRY STDOUT:        k tests::flaky ---", None),
        ("retry with a word for its number", "--- TRY one STDERR:     k tests::flaky ---", None),
    ];
    for (label, line, expected) in rows {
        assert_eq!(binary_header(line), expected, "{label}");
    }
}

#[test]
fn a_running_line_a_test_printed_is_not_a_header() {
    assert_eq!(binary_header("Running migration (v2)"), None);
    assert_eq!(binary_header("Running the fixture server"), None);
    assert_eq!(binary_header("Running tests/api.rs"), None);
}

#[test]
fn other_lines_are_not_headers() {
    assert_eq!(binary_header("test tests::a ... ok"), None);
    assert_eq!(binary_header("---- tests::a stdout ----"), None);
    assert_eq!(binary_header("------------"), None);
    assert_eq!(binary_header(""), None);
}
