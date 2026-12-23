use crate::{changed_listing::changed_listing, folder_reason::folder_reason, World};
use std::collections::{BTreeMap, BTreeSet};

type Rows = Vec<(String, String, String)>;

pub(crate) fn own_folder_picks<'a>(
    world: &World,
    own: BTreeMap<&str, Vec<&'a String>>,
    above: &mut BTreeMap<&str, Vec<&'a String>>,
    mut listing_readers: BTreeMap<&str, BTreeSet<(String, String)>>,
    listing_members: &mut impl FnMut(Rows, &[&String]) -> Result<Rows, String>,
    built: &mut Rows,
) -> Result<(), String> {
    for (folder, mut files) in own {
        if let Some(nested) = above.remove(folder) {
            files.extend(nested);
        }
        let why = folder_reason(folder, files.len());
        let read = listing_readers.remove(folder).unwrap_or_default();
        built.extend(listing_members(changed_listing(world, folder, &read, &why)?, &files)?);
    }
    Ok(())
}
