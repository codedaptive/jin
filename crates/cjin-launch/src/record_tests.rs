// codechi:test zut
use super::*;
use cjin_cases::TestKind;
use cjin_rows::{Row, CLAIM};
use store_memory::Memory;

#[test]
fn record_drops_the_whole_file_run_only_for_left_out_reads() {
    let [a, b] = ["A", "B"].map(|name| TestCase {
        id: format!("p:pair.py::{name}"), runner: "p".into(),
        kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let ids = [a.id.clone(), b.id.clone()];
    let dropped = vec![(a.clone(), "left/out.rs".into()), (b.clone(), "left/out.rs".into())];
    let sparse = BTreeSet::from(["left/out.rs".to_string()]);
    for (label, left_out, kind, grouped, saved, expected) in [
        ("worktree", sparse.clone(), WT, false, 0, &dropped),
        ("stat", sparse.clone(), STAT, false, 0, &dropped),
        ("claim", sparse.clone(), CLAIM, false, 2, &vec![]),
        ("group member", sparse, WT, true, 0, &dropped),
        ("full checkout", BTreeSet::new(), WT, false, 2, &vec![]),
    ] {
        let launch = Launch { left_out, ..Launch::default() };
        let db = Memory::default();
        let mut report = Report::default();
        let mut omitted = Vec::new();
        let runs = [(&a, Row::new(kind, "left/out.rs", "-")), (&b, Row::new(WT, "kept.rs", "hash"))]
            .into_iter().map(|(case, row)| {
                let (rows, group) = if grouped && case == &a {
                    (vec![], Some(("build".into(), "hash".into(), vec![row])))
                } else { (vec![row], None) };
                Completed { case, why: &[], run: TestRun {
                    input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
                    leftovers: vec![], duration_ms: 1, rows, group,
                } }
            }).collect();
        record(&launch, &db, "host", &mut report, runs, &mut omitted).unwrap();
        assert_eq!(db.observations_of(&ids).unwrap().len(), saved, "{label}");
        assert_eq!(report.ran.len(), saved, "{label}");
        assert!(report.pending.is_empty(), "{label}");
        assert!(report.findings.is_empty(), "{label}");
        assert_eq!(&omitted, expected, "{label}");
    }
}
