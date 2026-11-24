use serde_json::Value;

use crate::build::signature_valid;
use crate::receipt::{id_matches_text, Receipt};

use super::Narrowing;

/// Whether `narrowing`'s build and signature rules let `receipt` answer; a refused receipt is not skipped to reach an
/// older one: it shadows the older receipts it competes with: in `narrowed_candidates` those of its key, platform and
/// class; in `standing_for_key` every counted receipt of its platform. Under `require_signature` the receipt needs
/// a valid build signature (`signature_valid`), and a reach receipt's base receipt needs one too, since the base
/// answers with it. The base is verified as a file is on read: its id must be the hash of its own carried text, then
/// its build signature must be valid over that id; a base that does not read as a receipt is not admitted. The base's
/// signature may come from any build (its own `build` is not compared), since a base is usually an older build's run.
/// Under `build` the receipt must meet all of that and also be made by that build: a receipt whose `build` field names
/// the build but whose signature is missing or wrong does not count. With both off every receipt is admitted.
pub(crate) fn narrowing_admits(receipt: &Receipt, narrowing: &Narrowing) -> bool {
    let signed = || {
        signature_valid(receipt) && receipt.reach.as_ref().is_none_or(|reach| base_signed(&reach.base_receipt))
    };
    let signed_needed = narrowing.require_signature || narrowing.build.is_some();
    (!signed_needed || signed())
        && narrowing.build.as_ref().is_none_or(|build| receipt.build.as_ref() == Some(build))
}

/// Whether a carried base receipt is signed as a read file would be: `signature_valid` trusts the id, and no read
/// has checked this embedded JSON, so its id is first checked against the hash of its text as carried.
fn base_signed(base_receipt: &Value) -> bool {
    id_matches_text(base_receipt)
        && serde_json::from_value::<Receipt>(base_receipt.clone()).is_ok_and(|base| signature_valid(&base))
}
