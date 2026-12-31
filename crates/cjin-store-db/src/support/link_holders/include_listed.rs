use super::{among, non_text_digests, IndexedDigests, InputOwners, CHUNK};
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::support::usable_sets::usable_sets;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{Db, DbError};
use cjin_rows::program_hash;
use std::collections::BTreeSet;

impl IndexedDigests {
    pub(super) fn include_listed(&self, store: &dyn RowStore, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
        let reached: Vec<_> = self.digests.iter().map(String::as_str).collect();
        let usable = usable_sets(store, &reached)?;
        let failed: Vec<_> = reached.into_iter().filter(|digest| !usable.contains(*digest)).collect();
        let mut missing: BTreeSet<_> = failed.iter().copied().collect();
        for chunk in failed.chunks(CHUNK) {
            let which = among("input_sets", "digest", chunk);
            let sets = store.query_projected("input_sets", &["digest"], Some(&which), &[], None, None).map_err(Db::kit)?;
            for set in sets {
                let Some(digest @ TypedValue::Text(id)) = set.get("digest") else { continue };
                missing.remove(id.as_str());
                let test = InputOwners::for_digest(store, Some(digest))?;
                unread.push(unread_input("input_sets", vec![Some(digest.clone())], &test, "its members cannot be read"));
            }
        }
        if !missing.is_empty() {
            name_missing_digests(store, &missing, unread)?;
        }
        Ok(())
    }
}

fn name_missing_digests(store: &dyn RowStore, missing: &BTreeSet<&str>, unread: &mut Vec<Unmet>) -> Result<(), DbError> {
    for which in non_text_digests("input_sets") {
        let sets = store.query_projected("input_sets", &["digest", "members"], Some(&which), &[], None, None).map_err(Db::kit)?;
        for set in sets {
            let Err(reason) = set.text_in("digest", "digest") else { continue };
            let Ok(data) = set.text_in("members", "members") else { continue };
            let digest = program_hash(data.as_bytes());
            if !missing.contains(digest.as_str()) { continue; }
            let test = InputOwners::for_digest(store, Some(&TypedValue::Text(digest)))?;
            unread.push(unread_input("input_sets", vec![set.get("digest").cloned()], &test, &reason));
        }
    }
    Ok(())
}
