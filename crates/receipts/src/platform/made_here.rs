use crate::receipt::Receipt;

use super::Here;

/// Whether `receipt` was made here (spec s12 `--here`): on `here`'s platform, with every tool the receipt records
/// at the version `here` has. A recorded tool that `here` lacks, or has at another version, makes it not; tools
/// `here` has that the receipt does not record do not matter.
pub(crate) fn made_here(receipt: &Receipt, here: &Here) -> bool {
    receipt.platform == here.platform
        && receipt.tools.iter().all(|(tool, version)| here.tools.get(tool) == Some(version))
}
