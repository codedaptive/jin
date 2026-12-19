use super::inputs::{positions_of, Inputs};
use super::predicates::{eq, keys, values};
use super::Database;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate};
use ccsrv_db::{text_of, Db, DbError};
use cjin_rows::Row;
use std::collections::{HashMap, HashSet};

impl Database {
    pub(super) fn publish<T>(
        &self,
        call: &str,
        rows_of: impl Fn() -> Vec<Row>,
        prepare: impl Fn(&mut Inputs) -> Result<T, String>,
        save: impl Fn(&dyn RowStore, T, &[String]) -> Result<(), DbError>,
    ) -> Result<(), String> {
        if self.1 < super::INDEXED {
            return Err("cannot publish to a legacy reader".into());
        }
        let since = std::time::Instant::now();
        let wanted = rows_of();
        let wanted: Vec<&Row> = wanted.iter().collect();
        loop {
            let (start, positions) = self.read_for_save(call, |store| {
                Ok((store.count("input_rows", None).map_err(Db::kit)?, positions_of(store, &wanted)?))
            }).map_err(|e| e.to_string())?;
            let mut inputs = Inputs { start, positions, added: vec![], sets: HashMap::new(), links: vec![], groups: HashSet::new() };
            let prepared = prepare(&mut inputs)?;
            let Inputs { added, sets, links, .. } = inputs;
            let committed = self.write(call, |store| {
                if !added.is_empty() && store.count("input_rows", None).map_err(Db::kit)? != start {
                    return Ok(false);
                }
                for (offset, row) in added.iter().enumerate() {
                    let position = (start + offset) as i64;
                    let text = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
                    store.insert("input_rows", values(&text, &[("position", position)])).map_err(Db::kit)?;
                }
                for (digest, members) in &sets {
                    if store.count("input_sets", Some(&eq("input_sets", "digest", digest))).map_err(Db::kit)? != 0 {
                        continue;
                    }
                    let data = serde_json::to_string(members).map_err(|e| DbError::Backend(e.to_string()))?;
                    store.insert("input_sets", values(&[("digest", digest), ("members", &data)], &[])).map_err(Db::kit)?;
                    for &position in members {
                        store.insert("input_members", values(&[("digest", digest)], &[("position", position as i64)])).map_err(Db::kit)?;
                    }
                }
                let mut replaced = Vec::new();
                for link in &links {
                    let which = StoragePredicate::And(["scope", "owner", "key"].map(|column| {
                        StoragePredicate::Eq(Column::new("input_links", column), link[column].clone())
                    }).into());
                    for old in store.query("input_links", Some(&which), &[], Some(1), None).map_err(Db::kit)? {
                        if old.get("digest") != link.get("digest") {
                            replaced.push(text_of(&old, "digest"));
                        }
                    }
                    store.upsert("input_links", link.clone(), &keys(&["scope", "owner", "key"])).map_err(Db::kit)?;
                }
                save(store, prepared, &replaced)?;
                Ok(true)
            }).map_err(|e| e.to_string())?;
            if committed {
                self.saved(call, since);
                return Ok(());
            }
        }
    }
}
