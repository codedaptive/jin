use super::next_position;
use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, OrderDirection, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use std::cmp::Ordering;

fn compare_int_float(integer: i64, float: f64) -> Ordering {
    if float < -9223372036854775808.0 { return Ordering::Greater; }
    if float >= 9223372036854775808.0 { return Ordering::Less; }
    integer.cmp(&(float as i64)).then_with(|| 0.0_f64.partial_cmp(&float.fract()).unwrap())
}

fn compare_positions(left: &TypedValue, right: &TypedValue) -> Ordering {
    use TypedValue::{Blob, Float, Int, Null, Text};
    let rank = |value: &TypedValue| match value {
        Null => 0, Int(_) | Float(_) => 1, Text(_) => 2, Blob(_) => 3, _ => unreachable!(),
    };
    match (left, right) {
        (Int(a), Int(b)) => a.cmp(b),
        (Float(a), Float(b)) => a.partial_cmp(b).unwrap(),
        (Int(a), Float(b)) => compare_int_float(*a, *b),
        (Float(a), Int(b)) => compare_int_float(*b, *a).reverse(),
        (Text(a), Text(b)) => a.cmp(b),
        (Blob(a), Blob(b)) => a.cmp(b),
        _ => rank(left).cmp(&rank(right)),
    }
}

struct Positions {
    rows: Vec<TypedValue>,
    members: Vec<TypedValue>,
}

impl RowStore for Positions {
    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let [clause] = order else { unreachable!() };
        assert_eq!(clause.column.name, "position");
        let mut positions = match table {
            "input_rows" => self.rows.clone(),
            "input_members" => self.members.clone(),
            _ => unreachable!(),
        };
        positions.sort_by(compare_positions);
        if matches!(clause.direction, OrderDirection::Descending) { positions.reverse(); }
        Ok(positions.iter().skip(offset.unwrap_or(0)).take(limit.unwrap_or(usize::MAX)).map(|position| {
            let mut row = values(&[], &[]);
            row.insert("position".into(), position.clone());
            StorageRow::new(row)
        }).collect())
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[test]
fn next_position_passes_over_unreadable_positions() {
    use TypedValue::{Blob, Float, Int, Null, Text};
    let cases = [
        ("blob and text ahead of integers", vec![Int(2)], vec![Int(5), Text("wrong".into()), Int(6), Blob(vec![0])], 7),
        ("readable row", vec![Int(4)], vec![], 5),
        ("empty tables", vec![], vec![], 0),
        ("float ahead of integer", vec![Int(2)], vec![Int(3), Float(9.5)], 4),
        ("only unreadable members", vec![], vec![Text("a".into()), Null, Text("x".into())], 0),
        ("null member", vec![Int(8)], vec![Null], 9),
        ("unreadable input row", vec![Text("wrong".into())], vec![], 0),
        ("unreadable row above readable", vec![Int(1), Text("wrong".into())], vec![Int(0)], 2),
    ];
    let mut failures = Vec::new();
    for (label, rows, members, expected) in cases {
        let actual = next_position(&Positions { rows, members }).unwrap();
        if actual != expected { failures.push(format!("{label}: got {actual}, expected {expected}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
