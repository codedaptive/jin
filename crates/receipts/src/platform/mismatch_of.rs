use crate::receipt::Receipt;

use super::{Here, Mismatch, UNREADABLE_VERSION};

/// What keeps `receipt` from answering on `here` (spec s8), or `None` when it was made here. The platform is checked
/// first; then the receipt's tools in name order, and the first one recorded as `UNREADABLE_VERSION`, missing from
/// `here`, at another version in `here`, or `UNREADABLE_VERSION` in `here` is the mismatch. Tools `here` has that the
/// receipt does not record do not matter.
pub fn mismatch_of(receipt: &Receipt, here: &Here) -> Option<Mismatch> {
    if receipt.platform != here.platform {
        return Some(Mismatch::Platform { recorded: receipt.platform.clone(), current: here.platform.clone() });
    }
    receipt
        .tools
        .iter()
        .find(|(name, recorded)| {
            recorded.as_str() == UNREADABLE_VERSION || here.tools.get(*name) != Some(*recorded)
        })
        .map(|(name, recorded)| Mismatch::Tool {
            name: name.clone(),
            recorded: recorded.clone(),
            current: here.tools.get(name).cloned(),
        })
}
