use super::named_by_membership;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use cjin_rows::program_hash;

struct OldInputs {
    link: Values,
    members: &'static str,
    rows: Vec<Values>,
}

impl RowStore for OldInputs {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = match table {
            "input_links" => vec![self.link.clone()],
            "input_sets" => vec![values(&[("members", self.members)], &[])],
            "input_rows" => self.rows.clone(),
            _ => unreachable!(),
        };
        Ok(rows.into_iter().map(StorageRow::new).collect())
    }

    fn count(&self, table: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        assert_eq!(table, "input_rows");
        Ok(self.rows.len())
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn named_by_membership_keys_unread_inputs_by_the_old_record() {
    use TypedValue::{Int, Text};
    let text = |s: &str| Some(Text(s.into()));
    let digest = program_hash(b"[3]");
    let three = program_hash(b"[3,4,5]");
    let readable = values(&[("kind", "wt"), ("name", "a.rs"), ("hash", "h")], &[("position", 3)]);
    let damaged = values(&[("kind", "wt"), ("name", "a.rs")], &[("position", 3), ("hash", 9)]);
    let links = [values(&[("scope", "group"), ("owner", "build:cargo:a"), ("key", "new")], &[])];
    let name = "the cargo build inputs of a";
    for (case, old_digest, members, rows, expected) in [
        ("non-text digest", Int(5), "[3]", vec![], vec![(
            vec![text("inputs"), text("input_links"), text("group"), text("build:cargo:a"), text("old")],
            name, "its digest cannot be read",
        )]),
        ("unreadable set", Text(digest.clone()), "[4]", vec![], vec![(
            vec![text("inputs"), text("input_sets"), text(&digest)], name, "its members cannot be read",
        )]),
        ("damaged listed row", Text(digest.clone()), "[3]", vec![damaged], vec![(
            vec![text("inputs"), text("input_rows"), Some(Int(3)), text("wt"), text("a.rs"), Some(Int(9))],
            name, "its hash cannot be read",
        )]),
        ("listed positions with no row", Text(three.clone()), "[3,4,5]", vec![readable.clone()], vec![(
            vec![text("inputs"), text("input_sets"), text(&three)], name, "its members cannot be read",
        )]),
        ("readable listed row", Text(digest), "[3]", vec![readable], vec![]),
    ] {
        let mut link = values(&[("scope", "group"), ("owner", "build:cargo:a"), ("key", "old")], &[]);
        link.insert("digest".into(), old_digest);
        let unmet = named_by_membership(&OldInputs { link, members, rows }, &links).unwrap();
        let actual: Vec<_> = unmet.iter().map(|item| {
            (item.key.clone(), item.unread.name.as_str(), item.unread.reason.as_str())
        }).collect();
        assert_eq!(actual, expected, "{case}");
    }
}
