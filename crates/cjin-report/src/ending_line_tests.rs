// codechi:test zut
use crate::ending_line::ending_line;

macro_rules! rows {
    ($($name:ident: $line:expr, $expected:literal;)*) => {
        $(#[test]
        fn $name() { assert_eq!(ending_line($line), $expected); })*
    };
}

rows! {
    told_line: "Jin was told to stop; 1 run ended. Run the same command again to do the work. told", true;
    told_line_of_several_runs: "Jin was told to stop; 3 runs ended. Run the same command again to do the work. told", true;
    told_line_not_kept: "Jin was told to stop; 1 run ended. Run the same command again to do the work. told. What finished is not kept.", true;
    bound_line: "the bound passed. cut", true;
    bound_line_before_any_launch: "the bound passed before the first test could be launched; 0 test runs started. cut", true;
    bound_line_with_tests_left: "the bound passed; tests left: py:a/test_x.py::t1 (1); roots not listed: py:b. cut", true;
    bound_line_not_kept: "the bound passed. cut. What finished is not kept.", true;
    runner_told_stop: "test_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", false;
    runner_told_stop_not_kept: "test_three was stopped, with every process it started, when Jin was told to stop; it runs again on the next call. What finished is not kept.", false;
    runner_bound_stop: "py:a/test_a.py::test_a was stopped at the bound --within gave this invocation after 1.0 s, before it ended; it runs again on the next call.", false;
    runner_build_bound_stop: "the Cargo build was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.", false;
    ting_bound_stop: "ccting reach was stopped at the bound --within gave this invocation, with every process it started.", false;
    runner_not_started: "git status was not started, because Jin was told to stop; it runs again on the next call.", false;
    cli_told_line:"cjin was told to stop: it ended 1 run and launched nothing more.", true;
    failed_runner_told_stop: "1:x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", false;
    failed_runner_bound_stop: "1:test was stopped at the bound --within gave this invocation", false;
    told_outcome_without_runs: "Jin was told to stop before it started", false;
    failure: "ran fail  0.50s py:t", false;
    dispute: "zone:a zut: the store refused its receipt: py:t is disputed: a run of the same code did not pass.", false;
    no_progress: "2 test runs started, and neither a finished test nor the whole listing of a root was saved.", false;
    failed_save: "store not ready, results not kept: database unavailable", false;
    ting_not_ready: "Ting not ready: gone", false;
    ting_signal: "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.", false;
    ting_reach_signal: "ccting reach was ended because Jin was told to stop, ...", false;
    ting_placement_stop: "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.", false;
    core_told_line_naming_a_ting_stop: "Jin was told to stop; 1 run ended. Run the same command again to do the work. ccting reach was ended because Jin was told to stop, ...", true;
}
