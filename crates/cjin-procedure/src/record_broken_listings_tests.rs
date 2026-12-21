// codechi:test zut
use crate::record_broken_listings::record_broken_listings;
use cjin_cases::{TestCase, TestKind};
use cjin_discovery::Refused;
use cjin_report::Report;

#[test]
fn bounds_pending_listings_but_only_broken_builds_fail() {
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let expected = "py:a: 10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    for (traced, build_failed) in [(true, false), (false, true)] {
        let case = TestCase {
            id: "py:a/test.py::test_a".into(), runner: "py".into(),
            kind: TestKind::Pytest { node: "a/test.py::test_a".into() },
        };
        let mut refused = Refused::default();
        let entries = if traced { &mut refused.traced } else { &mut refused.broken };
        entries.push(("py:a".into(), diagnosis.clone()));
        refused.messages.push(format!("py:a: {diagnosis}"));
        refused.pending.push((case, refused.messages.clone()));
        let mut report = Report::default();
        record_broken_listings(&mut refused, &mut report);
        assert_eq!(refused.messages, [expected], "traced={traced}");
        assert_eq!(refused.pending[0].1, [expected], "traced={traced}");
        assert_eq!(report.build_failed, build_failed, "traced={traced}");
    }
}
