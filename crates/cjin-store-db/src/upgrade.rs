use super::predicates::*;
use ccsrv_db::{int_of, text_of, Db, DbError};

pub(super) fn index_inputs(db: &Db) -> Result<(), DbError> {
    db.write(|store| {
        if store.count("input_rows", None).map_err(Db::kit)? != 0 || store.count("input_blocks", None).map_err(Db::kit)? == 0 {
            return Ok(());
        }
        let mut blocks = store.query("input_blocks", None, &[], None, None).map_err(Db::kit)?;
        blocks.sort_unstable_by_key(|b| int_of(b, "id"));
        let mut position = 0i64;
        for (index, block) in blocks.iter().enumerate() {
            if int_of(block, "id") != index as i64 {
                return Err(DbError::Backend("missing input block".into()));
            }
            for row in super::decode_rows(&text_of(block, "data")).map_err(DbError::Backend)? {
                let text = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
                store.insert("input_rows", values(&text, &[("position", position)])).map_err(Db::kit)?;
                position += 1;
            }
        }
        for set in store.query("input_sets", None, &[], None, None).map_err(Db::kit)? {
            let digest = text_of(&set, "digest");
            let members: Vec<i64> = serde_json::from_str(&text_of(&set, "members")).map_err(|e| DbError::Backend(e.to_string()))?;
            for member in members {
                store.upsert("input_members", values(&[("digest", &digest)], &[("position", member)]), &keys(&["digest", "position"]))
                    .map_err(Db::kit)?;
            }
        }
        Ok(())
    })
}
