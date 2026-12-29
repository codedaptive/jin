use super::{among::among, among_ints::among_ints, chunk::CHUNK, owner_words::owner_words, predicates::all_eq};
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, MISSING};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use cjin_rows::{Row, GROUP};

impl Database {
    pub(super) fn stored_members(&self, store: &dyn RowStore, name: &str, hash: &str) -> Result<Vec<Row>, DbError> {
        let which = all_eq("groups", &[("name", name), ("hash", hash)]);
        let found = store.query("groups", Some(&which), &[], None, None).map_err(Db::kit)?;
        match whole_group(&found, name) {
            Ok(rows) => Ok(rows),
            Err(mut damage) => {
                if let Some(test) = group_test(store, name, hash)? {
                    for member in &mut damage {
                        member.unread.name.clone_from(&test);
                    }
                }
                self.meet(damage);
                Ok(Vec::new())
            }
        }
    }
}

fn whole_group(found: &[StorageRow], name: &str) -> Result<Vec<Row>, Vec<Unmet>> {
    let mut members = Vec::with_capacity(found.len());
    let mut damage = Vec::new();
    for row in found {
        let cells = ["kind", "member", "member_hash"].map(|column| row.text_in(column, column));
        match cells {
            [Ok(kind), Ok(member), Ok(hash)] => members.push(Row::new(kind, member, hash)),
            bad => {
                let reason = bad.into_iter().filter_map(Result::err).collect::<Vec<_>>().join("; ");
                let identity = ["name", "hash", "kind", "member"].map(|column| row.get(column).cloned());
                damage.push(unread_stored("groups", identity.into(), &owner_words("group", name), MISSING, &reason));
            }
        }
    }
    if damage.is_empty() { Ok(members) } else { Err(damage) }
}

fn group_test(store: &dyn RowStore, name: &str, hash: &str) -> Result<Option<String>, DbError> {
    let group = [("kind", GROUP), ("name", name), ("hash", hash)];
    let paths = store.query_projected("paths", &["test"], Some(&all_eq("paths", &group)), &[], None, None).map_err(Db::kit)?;
    let mut tests = paths.iter().filter_map(|row| row.text_in("test", "test").ok()).map(str::to_owned).collect::<Vec<_>>();
    let which = all_eq("input_rows", &group);
    let rows = store.query_projected("input_rows", &["position"], Some(&which), &[], None, None).map_err(Db::kit)?;
    let positions: Vec<_> = rows.iter().filter_map(|row| row.int_in("position", "position").ok()).filter(|p| *p >= 0).collect();
    for chunk in positions.chunks(CHUNK) {
        let which = among_ints("input_members", "position", chunk);
        let members = store.query_projected("input_members", &["digest"], Some(&which), &[], None, None).map_err(Db::kit)?;
        let digests: Vec<_> = members.iter().filter_map(|row| row.text_in("digest", "digest").ok()).collect();
        for chunk in digests.chunks(CHUNK) {
            let which = among("input_links", "digest", chunk);
            let links = store.query_projected("input_links", &["scope", "owner"], Some(&which), &[], None, None).map_err(Db::kit)?;
            tests.extend(links.iter().filter(|row| row.text_in("scope", "scope") == Ok("test"))
                .filter_map(|row| row.text_in("owner", "owner").ok()).map(str::to_owned));
        }
    }
    Ok(tests.into_iter().filter(|test| !test.is_empty()).min())
}

#[cfg(test)]
#[path = "stored_members_tests.rs"]
mod tests;
