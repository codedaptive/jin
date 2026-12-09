use serde::{Deserialize, Serialize};

use super::OutsideState;

/// One input a check declares in `outside` and its state when the run started (spec s8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutsideEntry {
    /// The `outside` entry exactly as `jin.toml` declares it, absolute or relative. Nothing worked out on the machine
    /// is recorded: no `~` expanded, no link followed, no relative entry made absolute. The check's definition already
    /// holds the same string, from the check file in the repository, so it adds nothing new to a shared receipt (spec
    /// s7).
    pub entry: String,
    pub state: OutsideState,
}
