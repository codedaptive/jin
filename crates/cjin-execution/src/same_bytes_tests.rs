use super::same_bytes;
use cjin_rows::Recorded;

#[test]
fn same_bytes_requires_a_comparable_match_without_another_writer() {
    let same = cjin_rows::blob_id(b"same");
    let different = cjin_rows::blob_id(b"different");
    let unreadable = format!("{}x", cjin_rows::UNREADABLE);
    let rows = [
        ("same hash", Recorded::Hash(same.as_str()), same.as_str(), false, true),
        ("different hash", Recorded::Hash(same.as_str()), different.as_str(), false, false),
        ("another writer", Recorded::Hash(same.as_str()), same.as_str(), true, false),
        ("no record", Recorded::Missing, same.as_str(), false, false),
        ("not comparable", Recorded::Uncomparable, same.as_str(), false, false),
        ("unreadable before and now", Recorded::Hash(unreadable.as_str()), unreadable.as_str(), false, false),
        ("unchecked before and now", Recorded::Hash(cjin_rows::UNCHECKED), cjin_rows::UNCHECKED, false, false),
        ("unreadable now", Recorded::Hash(same.as_str()), unreadable.as_str(), false, false),
        ("gone now", Recorded::Hash(same.as_str()), cjin_rows::ABSENT, false, false),
        ("gone before and now", Recorded::Hash(cjin_rows::ABSENT), cjin_rows::ABSENT, false, false),
    ];
    let mut failed = Vec::new();
    for (label, before, now, others_wrote, expected) in rows {
        let result = std::panic::catch_unwind(|| assert_eq!(same_bytes(before, now, others_wrote), expected, "{label}"));
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
