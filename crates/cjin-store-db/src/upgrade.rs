use super::predicates::*;
use ccsrv_db::{text_of, Db, DbError};

pub(super) fn index_inputs(db: &Db) -> Result<(), DbError> {
    db.write(|store| {
        if store.count("input_rows", None).map_err(Db::kit)? != 0 || store.count("input_blocks", None).map_err(Db::kit)? == 0 {
            return Ok(());
        }
        for (position, row) in super::legacy_rows::legacy_rows(store)?.into_iter().enumerate() {
            let position = i64::try_from(position).map_err(|_| DbError::Backend("input position out of range".into()))?;
            let text = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
            store.insert("input_rows", values(&text, &[("position", position)])).map_err(Db::kit)?;
        }
        for set in store.query("input_sets", None, &[], None, None).map_err(Db::kit)? {
            let Ok(members) = serde_json::from_str::<Vec<i64>>(&text_of(&set, "members")) else { continue };
            let digest = text_of(&set, "digest");
            for member in members {
                store.upsert("input_members", values(&[("digest", &digest)], &[("position", member)]), &keys(&["digest", "position"]))
                    .map_err(Db::kit)?;
            }
        }
        Ok(())
    })
}
