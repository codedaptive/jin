use super::link_holders::link_holders;
use super::read_links::read_links;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use std::collections::BTreeSet;

pub(super) type Link = (String, String, Option<String>);

impl Database {
    pub(super) fn links_of(&self, store: &dyn RowStore, scope: &str, owner: &str, key: Option<&str>) -> Result<Vec<Link>, DbError> {
        let (links, unread) = read_links(store, scope, owner, key)?;
        self.meet(unread);
        Ok(links)
    }

    pub(super) fn holders(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
        -> Result<BTreeSet<(String, String, String)>, DbError> {
        let (holders, unread) = link_holders(store, kind, name, hash)?;
        self.meet(unread);
        Ok(holders)
    }
}
