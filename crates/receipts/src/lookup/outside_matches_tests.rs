use crate::receipt::{OutsideEntry, OutsideState, Verdict};

use super::{fixture_receipt, outside_matches, Narrowing};

type Row = (&'static str, Vec<OutsideEntry>, Option<Vec<OutsideEntry>>, bool);

fn file(digest: &str) -> OutsideEntry {
    OutsideEntry { entry: "../data.csv".into(), state: OutsideState::File { digest: digest.into() } }
}

fn folder(digest: &str) -> OutsideEntry {
    OutsideEntry { entry: "../lab".into(), state: OutsideState::Folder { digest: digest.into() } }
}

fn checkout(commit: &str, changes_digest: &str) -> OutsideEntry {
    OutsideEntry {
        entry: "../sibling".into(),
        state: OutsideState::Checkout { commit: commit.into(), changes_digest: changes_digest.into() },
    }
}

fn absent() -> OutsideEntry {
    OutsideEntry { entry: "../gone".into(), state: OutsideState::Absent }
}

#[test]
fn outside_matches_only_the_asked_list_whole() {
    let all = vec![file("f1"), folder("d1"), checkout("c1", "e0")];
    // Each row: case, the receipt's outside states, the narrowing's `outside`, the answer.
    let rows: Vec<Row> = vec![
        ("not asked, receipt with states", all.clone(), None, true),
        ("not asked, receipt with none", vec![], None, true),
        ("equal lists", all.clone(), Some(all.clone()), true),
        ("different file digest", all.clone(), Some(vec![file("f2"), folder("d1"), checkout("c1", "e0")]), false),
        ("different folder digest", all.clone(), Some(vec![file("f1"), folder("d2"), checkout("c1", "e0")]), false),
        ("different checkout commit", all.clone(), Some(vec![file("f1"), folder("d1"), checkout("c2", "e0")]), false),
        ("same commit, uncommitted change", all.clone(), Some(vec![file("f1"), folder("d1"), checkout("c1", "e9")]),
            false),
        ("absent vs present", vec![absent()],
            Some(vec![OutsideEntry { entry: "../gone".into(), state: OutsideState::File { digest: "f1".into() } }]),
            false),
        ("absent vs absent", vec![absent()], Some(vec![absent()]), true),
        ("receipt with none, check declares inputs", vec![], Some(vec![file("f1")]), false),
        ("both empty", vec![], Some(vec![]), true),
        ("same entries in another order", all.clone(), Some(vec![folder("d1"), file("f1"), checkout("c1", "e0")]),
            false),
    ];
    for (case, recorded, asked, want) in rows {
        let mut receipt = fixture_receipt("r1", "linux-x86_64", 10, Verdict::Proven);
        receipt.code.outside = recorded;
        let narrowing = Narrowing { outside: asked, ..Default::default() };
        assert_eq!(outside_matches(&receipt, &narrowing), want, "{case}");
    }
}
