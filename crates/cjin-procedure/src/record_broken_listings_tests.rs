// codechi:test zut
use crate::record_broken_listings::record_broken_listings;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::Refused;

#[test]
fn bounds_only_tracer_faulted_listing_diagnoses() {
    let runner = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    let case = TestCase::parse("py:a/test_one.py::test_one", &runner).unwrap();
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let other = format!("py:ab: {diagnosis}");
    let messages = vec![format!("py:a: {diagnosis}"), other.clone()];
    let mut refused = Refused {
        tracer_faulted: vec!["py:a".into()],
        pending: vec![(case, messages.clone())],
        messages,
        ..Default::default()
    };
    record_broken_listings(&mut refused);
    let expected = ["py:a: 10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60", &other];
    let mut failures = Vec::new();
    for (field, actual) in [("messages", &refused.messages), ("pending", &refused.pending[0].1)] {
        if actual.as_slice() != expected {
            failures.push(format!("{field}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
