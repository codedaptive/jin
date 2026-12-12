use super::read_times::read_times;
use crate::text::RunLog;
use crate::TestTime;

fn time(name: &str, seconds: f64) -> TestTime {
    TestTime { name: name.to_string(), seconds }
}

const TWO_TARGETS: &str = "   Compiling timed_package v0.1.0 (/tmp/timed_package)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.61s
     Running unittests src/lib.rs (target/debug/deps/timed_package-1a2b3c4d)

running 2 tests
test tests::one ... ok
test tests::two ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s

     Running tests/two.rs (target/debug/deps/two-5e6f7a8b)

running 1 test
test second ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.05s

   Doc-tests timed_package

running 1 test
test src/lib.rs - add (line 3) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s

";

const WORKSPACE: &str = "     Running unittests src/lib.rs (target/debug/deps/alpha-0011aabb)

running 1 test
test tests::a ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/lib.rs (target/debug/deps/beta-2233ccdd)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/gamma-4455eeff)
";

const NEXTEST_RETRY: &str = "    Starting 2 tests across 1 binary
        PASS [   0.004s] adder tests::steady
   TRY 1 FAIL [   0.120s] adder tests::shaky
--- TRY 1 STDOUT:        adder tests::shaky ---

running 1 test
test tests::shaky ... FAILED

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s

  RETRY 2/2 [         ] adder tests::shaky
   TRY 2 PASS [   0.031s] adder tests::shaky
        SLOW [> 60.000s] adder tests::slow
       START             adder tests::slow
        SKIP [         ] adder tests::skipped
     SIGSEGV [   0.250s] adder tests::crash
------------
     Summary [   0.400s] 3 tests run: 2 passed (1 flaky), 1 failed, 1 skipped
";

const SUMMARY_IN_BLOCK: &str = "     Running unittests src/lib.rs (target/debug/deps/adder-99887766)
--- STDOUT:              adder tests::x ---

running 1 test
test tests::x ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

";

#[test]
fn read_times_gives_a_time_per_target_or_nextest_test() {
    let rows: Vec<(&str, &str, Vec<TestTime>)> = vec![
        (
            "a two-target cargo test with Doc-tests",
            TWO_TARGETS,
            vec![
                time("unittests src/lib.rs", 0.42),
                time("tests/two.rs", 1.05),
                time("Doc-tests timed_package", 0.17),
            ],
        ),
        (
            "a workspace with two unittests src/lib.rs, one target with no summary",
            WORKSPACE,
            vec![time("unittests src/lib.rs", 0.01), time("unittests src/lib.rs", 0.0)],
        ),
        (
            "a nextest run with a retry",
            NEXTEST_RETRY,
            vec![time("tests::steady", 0.004), time("tests::shaky", 0.031), time("tests::crash", 0.25)],
        ),
        ("a nextest block holding a summary", SUMMARY_IN_BLOCK, Vec::new()),
        (
            "a child's unprefixed summary before the target's own",
            "     Running tests/vcs/main.rs (target/debug/deps/vcs-5e95cb21)\n\nrunning 2 tests\n\
             ok. 1 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out; finished in 2.41s\n\
             test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.73s\n",
            vec![time("tests/vcs/main.rs", 7.73)],
        ),
    ];
    for (case, text, expected) in rows {
        assert_eq!(read_times(&RunLog::text(text)), expected, "{case}");
    }
}
