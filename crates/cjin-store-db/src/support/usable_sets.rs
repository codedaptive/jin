use super::among::among;
use super::chunk::CHUNK;
use super::members_of::members_of;
use super::missing_positions::missing_positions;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use std::collections::HashSet;

pub(super) fn usable_sets(store: &dyn RowStore, digests: &[&str]) -> Result<HashSet<String>, DbError> {
    let mut sets = Vec::new();
    let mut positions = HashSet::new();
    for chunk in digests.chunks(CHUNK) {
        let which = among("input_sets", "digest", chunk);
        let rows = store.query_projected("input_sets", &["digest", "members"], Some(&which), &[], None, None)
            .map_err(Db::kit)?;
        for row in rows {
            let digest = text_of(&row, "digest");
            if let Some(members) = members_of(&digest, &text_of(&row, "members")) {
                positions.extend(members.iter().copied());
                sets.push((digest, members));
            }
        }
    }
    if sets.is_empty() {
        return Ok(HashSet::new());
    }
    let missing = missing_positions(store, positions)?;
    Ok(sets.into_iter().filter(|(_, members)| members.iter().all(|p| !missing.contains(p)))
        .map(|(digest, _)| digest).collect())
}
