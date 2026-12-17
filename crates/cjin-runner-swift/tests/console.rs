// codechi:test zut
//! What Swift Testing's console lines say when its xUnit file was never written (ruling 73): which tests recorded an
//! issue or failed, by the name the console prints for each, and which tests each failure can be.
use cjin_runner_swift::{said_failed, said_passed, testing_failed, Ended};

/// What `swift test` printed (Swift 6.4) for a run stopped by a test that exits: two suites with a `bad()` each (one
/// fails), a test printed by its display name, parameterised tests, the details under an issue, and the summary.
const STOPPED: &str = "\u{100784}  Test run started.\n\
    \u{100784}  Suite B started.\n\
    \u{100784}  Test up(by:) started.\n\
    \u{100784}  Test bad() started.\n\
    \u{100784}  Test case passing 1 argument n \u{2192} 2 to up(by:) started.\n\
    \u{10105B}  Test bad() passed after 0.001 seconds.\n\
    \u{100784}  Test bad() started.\n\
    \u{100784}  Test \"Nice name\" started.\n\
    \u{100884}  Test bad() recorded an issue at T.swift:5:31: Expectation failed: cents(1) == 1\n\
    \u{100135}  only_A\n\
    \u{100135}  cents(1) == 1 \u{2192} false\n\
    \u{100784}  Test pair(_:_:) started.\n\
    \u{100884}  Test up(by:) recorded an issue with 1 argument n \u{2192} 2 at T.swift:8:47: Expectation failed: cents(n) == 100\n\
    \u{100135}  only_up\n\
    \u{100884}  Test bad() failed after 0.001 seconds with 1 issue.\n\
    \u{100884}  Suite A failed after 0.001 seconds with 1 issue.\n\
    \u{100884}  Test up(by:) with 2 test cases failed after 0.001 seconds with 1 issue.\n\
    \u{100884}  Test \"Nice name\" recorded an issue at T.swift:7:34: Expectation failed: cents(2) == 3\n\
    \u{100135}  only_nice\n\
    \u{100884}  Test \"Nice name\" failed after 0.001 seconds with 1 issue.\n\
    \u{100784}  Test stop() started.\n\
    \u{100884}  Test case passing 2 arguments n \u{2192} 1, s \u{2192} \"a\" to pair(_:_:) recorded an issue at T.swift:9:65: only_pair\n\
    Test Case '-[CoreTests.PriceTests testRound]' failed (0.010 seconds).\n\
    \u{100884}  Test run with 6 tests in 2 suites failed after 0.002 seconds with 4 issues.\n";

/// k13 review, list two (ruling 73): every failing test the console names is said, by the name it is printed with: a
/// display name (quoted), a parameterised test's end line without its count of test cases, an issue of one of its
/// test cases by the test's name; each with the details printed under its issue. The summary line, a suite's line and
/// XCTest's lines name no Swift Testing test.
#[test]
fn swift_testing_console_lines_say_which_tests_failed() {
    let failed = testing_failed(STOPPED);
    let names: Vec<&str> = failed.keys().map(String::as_str).collect();
    assert_eq!(names, ["\"Nice name\"", "bad()", "pair(_:_:)", "up(by:)"], "{failed:?}");
    assert!(failed["up(by:)"].contains("only_up") && failed["up(by:)"].contains("with 2 test cases failed"), "{failed:?}");
    assert!(failed["\"Nice name\""].contains("only_nice"), "{failed:?}");
    assert!(failed["bad()"].contains("only_A") && !failed["bad()"].contains("passed"), "{failed:?}");
    assert!(failed["pair(_:_:)"].contains("only_pair"), "{failed:?}");
}

/// k13 review, list two (ruling 73): each failure the console said is kept against every test it can be. `bad()` can
/// be either suite's and only one failed, so neither passes and both say Jin cannot tell; the display name can be only
/// the test whose function name was never printed; the parameterised tests are theirs; `stop()`, which said nothing,
/// has no end and runs again.
#[test]
fn each_failure_the_console_said_is_kept_against_every_test_it_can_be() {
    let ids: Vec<String> = ["A/bad()", "B/bad()", "nice()", "up(by:)", "pair(_:_:)", "stop()"].iter().map(|n| format!("CoreTests.{n}")).collect();
    let mut ended = Ended::new();
    said_failed(&mut ended, &ids, "CoreTests", STOPPED);
    let outcome = |name: &str| ended.get(&format!("CoreTests.{name}")).map(|end| end.outcome.as_str());
    for name in ["A/bad()", "B/bad()"] {
        assert_eq!(outcome(name), Some("error"), "{ended:?}");
        assert!(ended[&format!("CoreTests.{name}")].why.contains("cannot tell"), "{ended:?}");
    }
    for name in ["nice()", "up(by:)", "pair(_:_:)"] {
        assert_eq!(outcome(name), Some("fail"), "{name}: {ended:?}");
    }
    assert!(ended["CoreTests.nice()"].output.contains("only_nice"), "{ended:?}");
    assert_eq!(outcome("stop()"), None, "{ended:?}");
}

#[test]
fn a_stopped_run_keeps_the_passes_its_console_says_only_for_a_test_the_name_can_be_alone() {
    let output = "\u{100784}  Test one() started.\n\
        \u{10105B}  Test one() passed after 0.250 seconds.\n\
        \u{10105B}  Test two() passed after 0.001 seconds.\n\
        \u{10105B}  Test bad() passed after 0.001 seconds.\n\
        \u{100884}  Test bad() failed after 0.001 seconds with 1 issue.\n\
        \u{10105B}  Test case passing 1 argument n \u{2192} 2 to up(by:) passed after 0.001 seconds.\n\
        \u{100784}  Test slow() started.\n";
    let ids: Vec<String> = ["one()", "A/two()", "B/two()", "X/bad()", "up(by:)", "slow()"].iter().map(|n| format!("CoreTests.{n}")).collect();
    let mut ended = Ended::new();
    said_passed(&mut ended, &ids, "CoreTests", output);
    let names: Vec<&str> = ended.keys().map(String::as_str).collect();
    assert_eq!(names, ["CoreTests.one()"], "{ended:?}");
    assert_eq!(ended["CoreTests.one()"].outcome, "pass");
    assert!((ended["CoreTests.one()"].seconds - 0.25).abs() < 1e-9);
}
