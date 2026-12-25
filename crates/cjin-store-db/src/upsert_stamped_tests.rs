// codechi:test zut
use super::super::predicates::{keys, values};
use super::*;
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowKey, StorageResult, StorageRow};
use std::sync::Mutex;

struct Rows(Mutex<Vec<Values>>);

impl RowStore for Rows {
    fn upsert(&self, table: &str, row: Values, keys: &[String]) -> StorageResult<RowHandle> {
        let mut rows = self.0.lock().unwrap();
        rows.retain(|old| keys.iter().any(|key| old.get(key) != row.get(key)));
        rows.push(row);
        Ok(RowHandle::new(table, RowKey::nil()))
    }

    fn query(
        &self, _: &str, which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let Some(StoragePredicate::And(which)) = which else { panic!("the stand-in does not take {which:?}") };
        let matches = |row: &Values| which.iter().all(|one| {
            matches!(one, StoragePredicate::Eq(column, value) if row.get(&column.name) == Some(value))
        });
        Ok(self.0.lock().unwrap().iter().filter(|row| matches(row)).cloned().map(StorageRow::new).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        unreachable!()
    }

    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> {
        unreachable!()
    }

    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        unreachable!()
    }
}

fn row(owner: &str, key: &str, note: &str, time: i64) -> Values {
    values(&[("owner", owner), ("key", key), ("note", note)], &[("time", time)])
}

#[test]
fn upsert_stamped_writes_only_what_differs_beyond_the_stamp() {
    let one = || row("o", "1", "a", 10);
    let two = || row("o", "2", "b", 20);
    let cases = [
        ("absent key", row("o", "3", "a", 99), true, vec![one(), two(), row("o", "3", "a", 99)]),
        ("one key column differs", row("p", "1", "a", 99), true, vec![one(), two(), row("p", "1", "a", 99)]),
        ("identical", one(), false, vec![one(), two()]),
        ("only the stamp differs", row("o", "1", "a", 99), false, vec![one(), two()]),
        ("only the second row's stamp differs", row("o", "2", "b", 99), false, vec![one(), two()]),
        ("another column differs", row("o", "1", "c", 99), true, vec![two(), row("o", "1", "c", 99)]),
        ("another column differs, same stamp", row("o", "1", "c", 10), true, vec![two(), row("o", "1", "c", 10)]),
    ];
    for (name, new, wrote, expected) in cases {
        let rows = Rows(Mutex::new(vec![one(), two()]));
        let got = super::upsert_stamped(&rows, "t", new, &keys(&["owner", "key"]), "time");
        assert!(matches!(got, Ok(got) if got == wrote), "{name}");
        assert_eq!(rows.0.into_inner().unwrap(), expected, "{name}");
    }
}
