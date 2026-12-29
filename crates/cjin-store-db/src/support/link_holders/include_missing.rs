use super::CHUNK;
use crate::calls::readable_call::TypedRow;
use crate::support::missing_positions::missing_positions;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(super) fn include_missing(store: &dyn RowStore, positions: &mut Vec<i64>) -> Result<(), DbError> {
    let order = ["digest", "position"].map(|column| OrderClause::ascending(Column::new("input_members", column)));
    let numeric = StoragePredicate::Lt(Column::new("input_members", "position"), TypedValue::Text(String::new()));
    let mut missing = BTreeSet::new();
    let mut offset = 0;
    loop {
        let members = store.query_projected("input_members", &["position"], Some(&numeric), &order, Some(CHUNK), Some(offset))
            .map_err(Db::kit)?;
        let listed = members.iter().filter_map(|member| {
            usize::try_from(member.int_in("position", "position").ok()?).ok()
        }).collect();
        missing.extend(missing_positions(store, listed)?);
        if members.len() < CHUNK { break; }
        offset += CHUNK;
    }
    positions.extend(missing.into_iter().filter_map(|id| i64::try_from(id).ok()));
    Ok(())
}
