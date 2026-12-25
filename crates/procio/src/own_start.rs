use std::sync::OnceLock;

use crate::process_start::process_start;
use crate::start::Start;

static OWN_START: OnceLock<u128> = OnceLock::new();

pub fn own_start() -> u128 {
    *OWN_START.get_or_init(|| match process_start(std::process::id()) {
        Start::At(started) => started,
        Start::Gone | Start::Unknown => u128::MAX,
    })
}
