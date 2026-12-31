use super::input_owners::InputOwners;
use super::set_cache::SetCache;
use super::set_members::set_members;
use crate::calls::unmet::{unread_input, Unmet};
use ccsrv_db::persistence_kit::{RowStore, TypedValue::Text};
use ccsrv_db::DbError;
use cjin_rows::Row;
use cjin_store::SharedRows;

impl SetCache {
    pub(crate) fn load(
        &mut self, store: &dyn RowStore, digest: &str, swept: Option<&str>, unread: &mut Vec<Unmet>,
    ) -> Result<Option<SharedRows>, DbError> {
        let swept = swept.map(|name| if name == "?" { InputOwners::FALLBACK } else { name });
        if let Some(positions) = set_members(store, digest)? {
            self.learn(store, &positions, swept, unread)?;
            if swept.is_none() || positions.iter().all(|p| self.rows.contains_key(p)) {
                let members: Option<Vec<Row>> = positions.iter().map(|p| self.rows.get(p)?.clone()).collect();
                return Ok(members.map(SharedRows::from));
            }
        }
        if let Some(name) = swept {
            unread.push(unread_input("input_sets", vec![Some(Text(digest.into()))], name, "its members cannot be read"));
        }
        Ok(None)
    }
}
