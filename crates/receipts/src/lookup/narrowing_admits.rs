use serde_json::Value;

use crate::build::signature_valid;
use crate::platform::mismatch_of;
use crate::receipt::{id_matches_text, Receipt};

use super::{caller_env_matches, outside_matches, Narrowing};

/// Whether `narrowing`'s build, `here`, `outside` and `caller_env` rules, and the build signature every narrowed
/// lookup requires, let `receipt` answer; a refused receipt is not skipped to reach an older one: it shadows the older
/// receipts it competes with: in `narrowed_for_platforms` those of its key, platform and class; in `standing_for_key`
/// every counted receipt of its platform. The receipt always needs a valid build signature (`signature_valid`), and a
/// reach receipt's base receipt needs one too, since the base answers with it. The base is verified as a file is on
/// read: its id must be the hash of its own carried text, then its build signature must be valid over that id; a base
/// that does not read as a receipt is not admitted. The base's signature may come from any build (its `build` is not
/// compared with `narrowing.build`), since a base is usually an older build's run. Under `build` the receipt must also
/// be made by that build: a receipt whose `build` field names the build but whose signature is missing or wrong does
/// not count.
///
/// Under `here` a receipt is refused unless its platform and tools match this machine's (`mismatch_of`: another
/// platform, a recorded tool at another version, or `(unreadable)` recorded or read now), so write-back never takes
/// another platform's receipt. A lookup that judges a check's other named platforms as recorded uses
/// `admits_where_made`.
///
/// Under `outside` a receipt whose outside state differs from the asked one (`outside_matches`) is refused too, so as
/// the newest attempt it still stands and hides the older receipts it competes with: the newest governs and answers
/// only where its outside state matches (spec s8, s7). Under `caller_env` a receipt whose recorded names or values
/// differ from the caller's (`caller_env_matches`) is refused the same way: the newest governs and answers only where
/// the caller's values match (spec s8).
pub(crate) fn narrowing_admits(receipt: &Receipt, narrowing: &Narrowing) -> bool {
    signature_valid(receipt)
        && receipt.reach.as_ref().is_none_or(|reach| base_signed(&reach.base_receipt))
        && narrowing.build.as_ref().is_none_or(|build| receipt.build.as_ref() == Some(build))
        && narrowing
            .here
            .as_ref()
            .is_none_or(|here| mismatch_of(receipt, here).is_none())
        && outside_matches(receipt, narrowing)
        && caller_env_matches(receipt, narrowing)
}

/// Whether a carried base receipt is signed as a read file would be: `signature_valid` trusts the id, and no read
/// has checked this embedded JSON, so its id is first checked against the hash of its text as carried.
fn base_signed(base_receipt: &Value) -> bool {
    id_matches_text(base_receipt)
        && serde_json::from_value::<Receipt>(base_receipt.clone()).is_ok_and(|base| signature_valid(&base))
}
