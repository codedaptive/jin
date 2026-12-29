use crate::kept_listings::KeptListing;

pub(crate) fn notes_for<'a>(notes: &'a [KeptListing], source: &'a str) -> impl Iterator<Item = &'a KeptListing> + 'a {
    notes.iter().rev().filter(move |note| note.source == source)
}
