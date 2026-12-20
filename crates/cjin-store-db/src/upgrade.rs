use super::predicates::*;
use ccsrv_db::{text_of, Db, DbError};

pub(super) const UNREADABLE: i64 = -1;

pub(super) fn index_inputs(db: &Db) -> Result<(), DbError> {
    db.write(|store| {
        if store.count("input_rows", None).map_err(Db::kit)? != 0 {
            return Ok(());
        }
        let rows = super::legacy_rows::legacy_rows(store)?;
        for (position, row) in rows.iter().enumerate() {
            let position = i64::try_from(position).map_err(|_| DbError::Backend("input position out of range".into()))?;
            let text = [("kind", row.kind.as_str()), ("name", row.name.as_str()), ("hash", row.hash.as_str())];
            store.insert("input_rows", values(&text, &[("position", position)])).map_err(Db::kit)?;
        }
        for set in store.query("input_sets", None, &[], None, None).map_err(Db::kit)? {
            let digest = text_of(&set, "digest");
            let members = serde_json::from_str::<Vec<usize>>(&text_of(&set, "members")).ok();
            let readable = members.as_ref().is_some_and(|members| members.iter().all(|&member| member < rows.len()));
            let mut positions: Vec<i64> = members.unwrap_or_default().into_iter().filter_map(|member| i64::try_from(member).ok()).collect();
            if !readable {
                positions.push(UNREADABLE);
            }
            for position in positions {
                store.upsert("input_members", values(&[("digest", &digest)], &[("position", position)]), &keys(&["digest", "position"]))
                    .map_err(Db::kit)?;
            }
        }
        Ok(())
    })
}
