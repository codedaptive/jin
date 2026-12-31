use super::named_by_membership::named_by_membership;
use super::next_position::next_position;
use crate::support::inputs::Inputs;
use crate::support::owner_words::owner_words;
use crate::support::positions_of::positions_of;
use crate::support::predicates::{eq, keys, values, Values};
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::Database;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue::Text};
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;
use cjin_store::Held;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Instant;

enum Pass {
    Moved,
    Declined,
    Saved,
}

impl Database {
    pub(crate) fn publish<T, U>(
        &self,
        call: &str,
        since: Instant,
        rows_of: impl Fn() -> Vec<Row>,
        prepare: impl Fn(&mut Inputs) -> Result<T, String>,
        admit: impl Fn(&dyn RowStore, T, &mut Vec<Unmet>) -> Result<Option<U>, DbError>,
        save: impl Fn(&dyn RowStore, U, &BTreeMap<String, String>) -> Result<Held, DbError>,
    ) -> Result<(), String> {
        self.refuse_read_only(call)?;
        let wanted = rows_of();
        let wanted: Vec<&Row> = wanted.iter().collect();
        let mut again = None;
        loop {
            let (start, positions) = self.read_for_save(call, again, |store| {
                Ok((next_position(store)?, positions_of(store, &wanted)?))
            }).map_err(|e| self.failure(call, e))?;
            let mut inputs = Inputs { start, positions, added: vec![], sets: HashMap::new(), links: vec![], groups: HashSet::new() };
            let prepared = prepare(&mut inputs)?;
            let Inputs { added, sets, links, positions, .. } = inputs;
            let pass = self.write_holding(call, Self::marked, |store, unread| {
                if !added.is_empty() && next_position(store)? != start {
                    return Ok((Pass::Moved, None));
                }
                if !super::positions_hold::positions_hold(store, start, &positions, &sets)? {
                    return Ok((Pass::Moved, None));
                }
                let Some(admitted) = admit(store, prepared, unread)? else { return Ok((Pass::Declined, None)) };
                unread.extend(named_by_membership(store, &links)?);
                for (offset, row) in added.iter().enumerate() {
                    let position = (start + offset) as i64;
                    let text = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
                    store.insert("input_rows", values(&text, &[("position", position)])).map_err(Db::kit)?;
                }
                for (digest, members) in &sets {
                    save_set(store, digest, members)?;
                }
                let replaced = save_links(store, links, unread)?;
                Ok((Pass::Saved, Some(save(store, admitted, &replaced)?)))
            }).map_err(|e| self.failure(call, e))?;
            match pass {
                Pass::Moved => again = Some(since),
                Pass::Declined => return Ok(()),
                Pass::Saved => {
                    self.saved(call, since);
                    return Ok(());
                }
            }
        }
    }
}

fn save_links(
    store: &dyn RowStore, links: Vec<Values>, unread: &mut Vec<Unmet>,
) -> Result<BTreeMap<String, String>, DbError> {
    let columns = ["scope", "owner", "key"];
    let mut replaced = BTreeMap::new();
    for link in links {
        let which = StoragePredicate::And(columns.map(|column| {
            StoragePredicate::Eq(Column::new("input_links", column), link[column].clone())
        }).into());
        for old in store.query("input_links", Some(&which), &[], Some(1), None).map_err(Db::kit)? {
            if old.get("digest") == link.get("digest") { continue; }
            let (Text(scope), Text(owner)) = (&link["scope"], &link["owner"]) else { continue };
            let name = owner_words(scope, owner);
            match old.text_in("digest", "digest") {
                Ok(digest) => { replaced.entry(digest.to_owned()).or_insert(name); }
                Err(reason) => {
                    let identity = columns.map(|column| old.get(column).cloned());
                    unread.push(unread_input("input_links", identity.into(), &name, &reason));
                }
            }
        }
        store.upsert("input_links", link, &keys(&columns)).map_err(Db::kit)?;
    }
    Ok(replaced)
}

fn save_set(store: &dyn RowStore, digest: &str, members: &[usize]) -> Result<(), DbError> {
    let data = serde_json::to_string(members).map_err(|e| DbError::Backend(e.to_string()))?;
    let found = store.query_projected("input_sets", &["members"], Some(&eq("input_sets", "digest", digest)), &[], Some(1), None)
        .map_err(Db::kit)?;
    if found.first().is_some_and(|set| set.text_in("members", "members") == Ok(data.as_str())) {
        return Ok(());
    }
    store.delete("input_members", &eq("input_members", "digest", digest)).map_err(Db::kit)?;
    store.upsert("input_sets", values(&[("digest", digest), ("members", &data)], &[]), &keys(&["digest"])).map_err(Db::kit)?;
    for &position in members {
        store.insert("input_members", values(&[("digest", digest)], &[("position", position as i64)])).map_err(Db::kit)?;
    }
    Ok(())
}
