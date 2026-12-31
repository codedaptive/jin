use crate::removal::joins_dispute::joins_dispute;
use crate::removal::unread_to_remove::unread_to_remove;
use crate::StoredResult;
use std::collections::BTreeSet;

pub(crate) fn settled_removals(
    results: &[StoredResult],
    expired: &[&StoredResult],
    disputes: &BTreeSet<&String>,
    chosen: impl Fn(&StoredResult) -> bool,
) -> BTreeSet<*const StoredResult> {
    let mut whole: BTreeSet<&String> = BTreeSet::new();
    loop {
        let stays = |r: &StoredResult| chosen(r) || (whole.contains(&r.key) && joins_dispute(r));
        let mut removed: BTreeSet<_> = expired.iter().filter(|r| !stays(r)).map(|r| std::ptr::from_ref(*r)).collect();
        removed.extend(unread_to_remove(results, &removed, stays));
        let kept: BTreeSet<_> = results.iter()
            .filter(|r| disputes.contains(&r.key) && joins_dispute(r) && !removed.contains(&std::ptr::from_ref(*r)))
            .map(|r| &r.key).collect();
        if kept == whole {
            return removed;
        }
        whole = kept;
    }
}
