use super::predicates::*;
use super::repaired::MARKED;
use ccsrv_db::{text_of, Db, DbError};

pub(super) const UNREADABLE: i64 = -1;

pub(super) fn index_inputs(db: &Db) -> Result<(), DbError> {
    db.write(|store| {
        let member = |digest: &str, position: i64| {
            store.upsert("input_members", values(&[("digest", digest)], &[("position", position)]), &keys(&["digest", "position"]))
                .map_err(Db::kit)
        };
        if store.count("input_rows", None).map_err(Db::kit)? == 0 {
            for (position, row) in super::legacy_rows::legacy_rows(store)?.iter().enumerate() {
                let position = i64::try_from(position).map_err(|_| DbError::Backend("input position out of range".into()))?;
                let text = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
                store.insert("input_rows", values(&text, &[("position", position)])).map_err(Db::kit)?;
            }
            for set in store.query_projected("input_sets", &["digest", "members"], None, &[], None, None).map_err(Db::kit)? {
                let digest = text_of(&set, "digest");
                let positions = serde_json::from_str::<Vec<usize>>(&text_of(&set, "members")).unwrap_or_default();
                for position in positions.into_iter().filter_map(|p| i64::try_from(p).ok()) {
                    member(&digest, position)?;
                }
            }
        } else if super::repaired::repaired(store)? {
            return Ok(());
        }
        for digest in super::unreadable_sets::unreadable_sets(store)? {
            member(&digest, UNREADABLE)?;
        }
        store.upsert("call_ids", values(&[], &[("slot", MARKED), ("last", MARKED)]), &keys(&["slot"])).map_err(Db::kit)?;
        Ok(())
    })
}
