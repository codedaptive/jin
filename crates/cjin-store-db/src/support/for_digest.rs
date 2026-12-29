use super::input_owners::InputOwners;
use super::owner_words::owner_words;
use super::ranked_owner::ranked_owner;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};

impl InputOwners {
    pub(crate) fn for_digest(store: &dyn RowStore, digest: Option<&TypedValue>) -> Result<String, DbError> {
        let Some(raw) = digest.filter(|value| match value {
            TypedValue::Null => false,
            TypedValue::Text(text) => !text.is_empty(),
            TypedValue::Blob(bytes) => !bytes.is_empty(),
            _ => true,
        }) else {
            return Ok(Self::FALLBACK.into());
        };
        let which = StoragePredicate::Eq(Column::new("input_links", "digest"), raw.clone());
        let links = store.query_projected("input_links", Self::LINK_COLUMNS, Some(&which), &[], None, None).map_err(Db::kit)?;
        Ok(links.iter().filter(|link| link.get("digest") == Some(raw)).filter_map(ranked_owner).min()
            .map_or_else(|| Self::FALLBACK.into(), |(_, owner, scope)| owner_words(scope, owner)))
    }
}
