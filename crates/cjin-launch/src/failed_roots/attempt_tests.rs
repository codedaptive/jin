// codechi:test zut
use crate::failed_roots::FailedRoots;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Ending, RunError};
use std::collections::BTreeMap;

fn case(id: &str) -> TestCase {
    TestCase { id: id.into(), runner: "A".into(), kind: TestKind::Pytest { node: id.into() } }
}

#[test]
fn attempt_hands_back_the_runners_fatal_and_notes_it() {
    let roots = BTreeMap::new();
    let failed = FailedRoots::new(&roots);
    let (a, b) = (case("a"), case("b"));
    let line = "4:python3: pytest: not installed";
    let outcome = failed.attempt(&a, || Err(RunError::from(Ending::Fatal(line.into()))));
    assert!(matches!(&outcome, Err(RunError { ending: Ending::Fatal(text), .. }) if text == line), "{outcome:?}");
    assert!(failed.contains(&b));
    assert!(matches!(failed.attempt(&b, || panic!("its runner's launches ended")),
        Err(RunError { ending: Ending::NotStarted { .. }, .. })));
}

#[test]
fn a_second_failed_build_in_a_running_root_keeps_its_own_line() {
    let roots = BTreeMap::new();
    let failed = FailedRoots::new(&roots);
    let (first, second) = (case("one"), case("two"));
    let outcome = failed.attempt(&second, || {
        let inner = failed.attempt(&first, || Err(RunError::from(Ending::Fatal("1:first".into()))));
        assert!(matches!(inner, Err(RunError { ending: Ending::Fatal(text), .. }) if text == "1:first"));
        Err(RunError::from(Ending::Fatal("1:second".into())))
    });
    assert!(matches!(&outcome, Err(RunError { ending: Ending::Fatal(text), .. }) if text == "1:second"), "{outcome:?}");
    assert!(failed.contains(&second));
}
