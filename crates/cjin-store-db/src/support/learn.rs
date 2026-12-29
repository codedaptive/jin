use super::among_ints::among_ints;
use super::chunk::CHUNK;
use super::input_row::input_row;
use super::set_cache::SetCache;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

impl SetCache {
    pub(super) fn learn(
        &mut self, store: &dyn RowStore, positions: &[usize], swept: Option<&str>, unread: &mut Vec<Unmet>,
    ) -> Result<(), DbError> {
        let unknown: BTreeSet<_> = positions.iter().filter(|p| !self.rows.contains_key(p))
            .filter_map(|&p| i64::try_from(p).ok()).collect();
        let order = [OrderClause::ascending(Column::new("input_rows", "position"))];
        for chunk in unknown.into_iter().collect::<Vec<_>>().chunks(CHUNK) {
            let which = among_ints("input_rows", "position", chunk);
            for row in store.query("input_rows", Some(&which), &order, None, None).map_err(Db::kit)? {
                match input_row(&row) {
                    Ok((input, position)) => { self.rows.insert(position, Some(input)); }
                    Err(reason) => unread.push(self.damaged(store, &row, swept, &reason)?),
                }
            }
        }
        Ok(())
    }
}
