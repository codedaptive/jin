use super::failure_details::failure_details;
use crate::text::RunLog;

type Detail = (String, String, String, String);

/// A detail from output with no binary header before it.
fn detail(name: &str, place: &str, message: &str) -> Detail {
    detail_in("", name, place, message)
}

fn detail_in(binary: &str, name: &str, place: &str, message: &str) -> Detail {
    (binary.to_string(), name.to_string(), place.to_string(), message.to_string())
}

#[test]
fn reads_the_current_format_from_a_libtest_section() {
    let plain = "failures:\n\n---- tests::subtracts stdout ----\n\
        thread 'tests::subtracts' panicked at src/lib.rs:15:9:\n\
        assertion `left == right` failed\n  left: 1\n right: 2\n\
        note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n\nfailures:\n";
    assert_eq!(
        failure_details(&RunLog::text(plain)),
        vec![detail("tests::subtracts", "src/lib.rs:15:9", "assertion `left == right` failed\n  left: 1\n right: 2")]
    );
}

#[test]
fn the_message_stops_at_a_blank_line() {
    let plain = "thread 'a::b' panicked at src/a.rs:3:5:\nexplicit panic\n\nsome later text\n";
    assert_eq!(failure_details(&RunLog::text(plain)), vec![detail("a::b", "src/a.rs:3:5", "explicit panic")]);
}

#[test]
fn the_message_stops_at_a_backtrace_or_a_section_line() {
    let plain = "thread 'a::b' panicked at src/a.rs:3:5:\nboom\nstack backtrace:\n   0: rust_begin_unwind\n\
        thread 'a::c' panicked at src/a.rs:9:1:\nbang\n---- a::d stdout ----\n";
    assert_eq!(
        failure_details(&RunLog::text(plain)),
        vec![detail("a::b", "src/a.rs:3:5", "boom"), detail("a::c", "src/a.rs:9:1", "bang")]
    );
}

#[test]
fn reads_a_nextest_stderr_block() {
    let rows: [(&str, &str, Vec<Detail>); 2] = [
        (
            "plain block",
            "--- STDERR:              adder tests::subtracts ---\n\
             thread 'tests::subtracts' panicked at tests/math.rs:8:5:\nwrong sum\n\
             --- STDOUT:              adder tests::other ---\n",
            vec![detail_in("adder", "tests::subtracts", "tests/math.rs:8:5", "wrong sum")],
        ),
        (
            "each failed try's block",
            "--- TRY 1 STDERR:        k tests::flaky ---\n\
             thread 'tests::flaky' panicked at src/lib.rs:7:9:\nboom\n\n\
             --- TRY 2 STDERR:        k tests::flaky ---\n\
             thread 'tests::flaky' panicked at src/lib.rs:7:9:\nbang\n",
            vec![
                detail_in("k", "tests::flaky", "src/lib.rs:7:9", "boom"),
                detail_in("k", "tests::flaky", "src/lib.rs:7:9", "bang"),
            ],
        ),
    ];
    for (case, plain, expected) in rows {
        assert_eq!(failure_details(&RunLog::text(plain)), expected, "{case}");
    }
}

#[test]
fn each_libtest_panic_is_in_the_binary_whose_section_it_follows() {
    let plain = "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\n\
        running 1 test\ntest tests::parse ... FAILED\n\nfailures:\n\n---- tests::parse stdout ----\n\
        thread 'tests::parse' panicked at src/lib.rs:7:5:\nlib parse broke\n\n\
        \x20    Running tests/api.rs (target/debug/deps/api-4d5e6f)\n\n\
        running 1 test\ntest tests::parse ... FAILED\n\nfailures:\n\n---- tests::parse stdout ----\n\
        thread 'tests::parse' panicked at tests/api.rs:12:9:\napi parse broke\n\n";
    assert_eq!(
        failure_details(&RunLog::text(plain)),
        vec![
            detail_in("adder-1a2b3c unittests src/lib.rs", "tests::parse", "src/lib.rs:7:5", "lib parse broke"),
            detail_in("api-4d5e6f tests/api.rs", "tests::parse", "tests/api.rs:12:9", "api parse broke"),
        ]
    );
}

#[test]
fn reads_the_older_quoted_format_on_one_line() {
    let plain = "thread 'tests::old' panicked at 'called `Option::unwrap()` on a `None` value', src/lib.rs:20:13\n";
    assert_eq!(
        failure_details(&RunLog::text(plain)),
        vec![detail("tests::old", "src/lib.rs:20:13", "called `Option::unwrap()` on a `None` value")]
    );
}

#[test]
fn reads_the_older_quoted_format_over_several_lines() {
    let plain = "thread 'tests::old_eq' panicked at 'assertion failed: `(left == right)`\n  left: `1`,\n \
        right: `2`', src/lib.rs:15:9\nnote: run with `RUST_BACKTRACE=1`\n";
    assert_eq!(
        failure_details(&RunLog::text(plain)),
        vec![detail(
            "tests::old_eq",
            "src/lib.rs:15:9",
            "assertion failed: `(left == right)`\n  left: `1`,\n right: `2`"
        )]
    );
}

#[test]
fn an_older_message_that_ends_before_its_place_gives_nothing() {
    let plain = "thread 'tests::cut' panicked at 'message with no end\n\nnext\n";
    assert_eq!(failure_details(&RunLog::text(plain)), vec![]);
}

#[test]
fn main_and_unnamed_threads_name_no_test() {
    let plain = "thread 'main' panicked at src/main.rs:2:5:\nboom\n\n\
        thread '<unnamed>' panicked at src/worker.rs:7:9:\nworker died\n\n\
        thread 'tests::real' panicked at src/lib.rs:1:1:\nreal one\n";
    assert_eq!(failure_details(&RunLog::text(plain)), vec![detail("tests::real", "src/lib.rs:1:1", "real one")]);
}

#[test]
fn nothing_from_output_with_no_panic() {
    assert_eq!(failure_details(&RunLog::text("running 1 test\ntest a ... ok\n")), vec![]);
}

#[test]
fn reads_panic_lines_that_carry_a_thread_id() {
    let rows: Vec<(&str, &str, Vec<Detail>)> = vec![
        (
            "current format",
            "thread 'a::b' (200709960) panicked at src/x.rs:10:5:\nboom\n\n",
            vec![detail("a::b", "src/x.rs:10:5", "boom")],
        ),
        // Constructed: rustc stopped printing the quoted format before it added the thread id.
        (
            "older quoted format",
            "thread 'a::old' (42) panicked at 'gone wrong', src/lib.rs:20:13\n",
            vec![detail("a::old", "src/lib.rs:20:13", "gone wrong")],
        ),
        (
            "libtest section",
            "     Running unittests src/lib.rs (target/debug/deps/adder-1a2b3c)\n\nfailures:\n\n\
             ---- tests::parse stdout ----\n\n\
             thread 'tests::parse' (196646962) panicked at src/lib.rs:7:5:\nassertion `left == right` failed\n\n",
            vec![detail_in(
                "adder-1a2b3c unittests src/lib.rs",
                "tests::parse",
                "src/lib.rs:7:5",
                "assertion `left == right` failed",
            )],
        ),
        (
            "nextest block",
            "--- STDERR:              adder tests::subtracts ---\n\
             thread 'tests::subtracts' (7) panicked at tests/math.rs:8:5:\nwrong sum\n\
             --- STDOUT:              adder tests::other ---\n",
            vec![detail_in("adder", "tests::subtracts", "tests/math.rs:8:5", "wrong sum")],
        ),
        (
            "main and unnamed",
            "thread 'main' (1) panicked at src/main.rs:2:5:\nboom\n\n\
             thread '<unnamed>' (2) panicked at src/worker.rs:7:9:\nworker died\n",
            vec![],
        ),
        ("non-digit id", "thread 'a::b' (abc) panicked at src/x.rs:1:1:\nboom\n", vec![]),
        ("empty id", "thread 'a::b' () panicked at src/x.rs:1:1:\nboom\n", vec![]),
        ("other words", "thread 'a::b' (12) then panicked at src/x.rs:1:1:\nboom\n", vec![]),
    ];
    for (case, plain, expected) in rows {
        assert_eq!(failure_details(&RunLog::text(plain)), expected, "{case}");
    }
}
