use std::collections::BTreeSet;

use crate::build::signature_valid;
use crate::receipt::{key_of, Receipt};

/// The ids of the `receipts` another one replaces (spec s7, "One receipt standing for each check and platform"): X is
/// replaced when some Y in the directory, validly signed (`signature_valid`, any build), of the same check, key
/// (`key_of`) and platform, names X's id in its `replaces`; Y stands in X's place whatever their start times. A
/// receipt can name only one sealed before it, since an id is the hash of the text that names it, so no two receipts
/// replace each other. Each item is a receipt, whether it is in the directory, and the ids its text names in
/// `replaces`. Only a directory receipt replaces another, so which receipts it drops depends on the directory alone;
/// a store-only receipt is still a candidate and can be dropped. An unsigned or mismatched receipt proves nothing and
/// hides nothing (spec s7). A receipt named by one of another key or platform is kept, so a pair after a merge where
/// neither names the other still disputes (spec s7, "Parallel work merges").
pub(crate) fn replaced_ids<'a>(
    receipts: impl IntoIterator<Item = (&'a Receipt, bool, &'a [String])>,
) -> BTreeSet<String> {
    let receipts: Vec<_> = receipts.into_iter().collect();
    let namers: Vec<_> = receipts
        .iter()
        .filter(|(namer, in_directory, replaces)| *in_directory && !replaces.is_empty() && signature_valid(namer))
        .collect();
    receipts
        .iter()
        .filter(|(named, _, _)| {
            namers.iter().any(|(namer, _, replaces)| replaces.contains(&named.id) && same_place(namer, named))
        })
        .map(|(named, _, _)| named.id.clone())
        .collect()
}

/// Whether `a` and `b` are of the same check, key and platform: where one receipt stands in another's place.
fn same_place(a: &Receipt, b: &Receipt) -> bool {
    a.check.id == b.check.id && a.platform == b.platform && key_of(a) == key_of(b)
}
