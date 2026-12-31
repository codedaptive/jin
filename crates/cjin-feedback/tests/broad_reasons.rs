// codechi:test zut
use cjin_feedback::{feedback, Looked};
use cjin_rows::{Row, WT};

#[test]
fn broad_feedback_shows_ten_distinct_reasons_and_counts_the_rest() {
    let rows = [Row::new(WT, "pkg/lib.rs", "x")];
    let why: Vec<_> = (1..=12).map(|n| format!("r{n}")).collect();
    for (count, ending) in [
        (12, "this change ran them because: r1; r2; r3; r4; r5; r6; r7; r8; r9; r10; and 2 more."),
        (10, "this change ran them because: r1; r2; r3; r4; r5; r6; r7; r8; r9; r10."),
    ] {
        let first = Looked { id: "a", package: Some("pkg"), rows: &rows, duration_ms: Some(0), why: &why[..6], pytest: false };
        let second = Looked { id: "b", why: &why[5..count], ..first };
        let found = feedback(&[first, second], "ran", &[("pkg".into(), 51)].into(), &["pkg".into()].into(), false);
        assert!(found[0].nature.ends_with(ending), "{}", found[0].nature);
    }
}
