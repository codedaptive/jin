// codechi:test zut
use crate::ting_passed_over;
use cjin_ting::{NotReady, NotYetWhy, TingError};

#[test]
fn ting_passed_over_only_a_cut_short_answer_or_nothing_indexed_under_a_left_out_folder() {
    let left_out = |folder: &str| folder == "b/src";
    let rows = [
        ("cut_short", TingError::NotReady(NotReady::CutShort("x, y".into())), true),
        ("nothing_under_left_out", TingError::NothingIndexedUnder("b/src".into()), true),
        ("nothing_under_present", TingError::NothingIndexedUnder("a".into()), false),
        ("nothing_under_parent_of_left_out", TingError::NothingIndexedUnder("b".into()), false),
        ("failed_text_naming_left_out", TingError::NotReady(NotReady::Failed("Ting has nothing indexed under b/src.".into())), false),
        ("no_index", TingError::NotReady(NotReady::NoIndex), false),
        ("building", TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)), false),
        ("stale", TingError::NotReady(NotReady::Stale("b/src/x.rs".into())), false),
        ("not_found", TingError::NotFound, false),
        ("other", TingError::Other("bad reply".into()), false),
    ];
    let failures: Vec<_> = rows.iter()
        .filter(|(_, error, want)| ting_passed_over(error, left_out) != *want)
        .map(|(name, ..)| *name).collect();
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
