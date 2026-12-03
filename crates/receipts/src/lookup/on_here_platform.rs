use crate::receipt::Receipt;

use super::Narrowing;

/// Whether `receipt` takes part under `narrowing.here` for a check naming `platforms` (spec s8). With `here` `None`
/// every platform takes part. Under `here`, a receipt on `here`'s platform takes part, and so does one from another
/// platform `platforms` names: that platform is judged by its own receipts as recorded, since its tools cannot be read
/// here. Without named platforms only this platform takes part. A receipt that does not take part neither answers nor
/// shadows. A receipt on `here`'s platform whose tools do not match still takes part: `narrowing_admits` refuses it,
/// so as the newest attempt it hides older ones.
pub(crate) fn on_here_platform(receipt: &Receipt, narrowing: &Narrowing, platforms: &[String]) -> bool {
    narrowing
        .here
        .as_ref()
        .is_none_or(|here| receipt.platform == here.platform || platforms.contains(&receipt.platform))
}
