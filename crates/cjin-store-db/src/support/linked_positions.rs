use super::input_owners::InputOwners;
use super::owner_words::owner_words;
use super::ranked_owner::ranked_owner;
use super::set_members::set_members;
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

impl InputOwners {
    pub(crate) fn linked_positions<P: Eq + Hash + TryFrom<usize>>(
        store: &dyn RowStore, wanted: Option<&HashSet<P>>,
    ) -> Result<HashMap<P, String>, DbError> {
        let links = store.query_projected("input_links", Self::LINK_COLUMNS, None, &[], None, None).map_err(Db::kit)?;
        let mut readable: Vec<_> = links.iter().filter_map(|link| {
            let digest = link.text_in("digest", "digest").ok().filter(|d| !d.is_empty())?;
            Some((ranked_owner(link)?, digest))
        }).collect();
        readable.sort_unstable();
        let mut seen = HashSet::new();
        let mut owners = HashMap::new();
        for ((_, owner, scope), digest) in readable {
            if !seen.insert(digest) { continue; }
            for member in set_members(store, digest)?.unwrap_or_default() {
                let Ok(position) = P::try_from(member) else { continue };
                if wanted.is_none_or(|ids| ids.contains(&position)) {
                    owners.entry(position).or_insert_with(|| owner_words(scope, owner));
                }
            }
            if wanted.is_some_and(|ids| ids.len() == owners.len()) { break; }
        }
        Ok(owners)
    }
}
