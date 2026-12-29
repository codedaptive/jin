use crate::calls::readable_call::TypedRow;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(super) fn held_member(store: &dyn RowStore, digest: Option<&str>) -> Result<bool, DbError> {
    let Some(digest) = digest.filter(|value| !value.is_empty()) else { return Ok(false) };
    let which = eq("input_links", "digest", digest);
    let columns = ["scope", "owner", "key", "digest"];
    let links = store.query_projected("input_links", &columns, Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(links.iter().any(|link| {
        link.text_in("digest", "digest") == Ok(digest)
            && ["scope", "owner", "key"].iter().all(|column| link.text_in(column, column).is_ok_and(|s| !s.is_empty()))
    }))
}
