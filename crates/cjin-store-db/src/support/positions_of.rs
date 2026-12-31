use super::among::among;
use super::chunk::CHUNK;
use super::input_row::input_row;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;
use std::collections::{BTreeSet, HashMap, HashSet};

pub(crate) fn positions_of(store: &dyn RowStore, rows: &[&Row]) -> Result<HashMap<Row, usize>, DbError> {
    let wanted: HashSet<&Row> = rows.iter().copied().collect();
    let names: BTreeSet<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    let names: Vec<&str> = names.into_iter().collect();
    let mut found = HashMap::new();
    let order = ["position", "kind", "name", "hash"].map(|column| OrderClause::ascending(Column::new("input_rows", column)));
    for chunk in names.chunks(CHUNK) {
        for row in store.query("input_rows", Some(&among("input_rows", "name", chunk)), &order, None, None).map_err(Db::kit)? {
            match input_row(&row) {
                Ok((input, position)) if wanted.contains(&input) => { found.insert(input, position); }
                _ => {}
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
#[path = "positions_of_tests.rs"]
mod tests;
