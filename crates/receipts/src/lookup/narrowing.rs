use std::collections::BTreeMap;

use crate::platform::Here;
use crate::receipt::OutsideEntry;

/// What the caller narrows the answer by (spec s6, s12), and when it asks. The default's `now_ms` 0 is not a
/// time: a caller that sets `max_age_ms` must set `now_ms` too, or every receipt's age comes out 0 and counts as
/// fresh (`standing_for_key`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Narrowing {
    /// `Some(here)`: this machine's platform and tool versions: a receipt from this platform whose recorded tools do
    /// not all match (`mismatch_of`; `(unreadable)` never matches) is refused, so as the newest attempt it hides older
    /// ones. `narrowing_admits`, which write-back uses, refuses a receipt from another platform too. The lookups take
    /// each other platform a check names by its receipts as recorded (`admits_where_made`), since its tools cannot be
    /// read here; any other platform takes no part (`on_here_platform`). The spec has `ccjin run`, `status` and `show`
    /// ask with it by default and `proven` under `--here` (s6, s8); the caller sets it.
    /// `None`: any platform and tools (`--anywhere`).
    pub here: Option<Here>,
    /// `--max-age`: a `fresh` check's receipt counts when it is no older than this, in ms.
    pub max_age_ms: Option<u64>,
    /// The time the question is asked, in ms since the epoch; a receipt's age is measured to it.
    pub now_ms: u64,
    /// `--reach-ok`: a reach receipt counts together with the base receipt it carries (spec s13); false = only
    /// whole runs count.
    pub reach_ok: bool,
    /// `--flaky-ok`: a `flaky` check counts as proven for this call (spec s9, s12); false = only where the check sets
    /// `flaky_ok`.
    pub flaky_ok: bool,
    /// Only receipts made by this build and validly signed by it may answer (a caller asking for one build's answer
    /// passes that build; a reach receipt's carried base may be signed by any build); the newest attempt stands on its
    /// platform, so a newer receipt of another build on that platform leaves no answer there; `None`: any build counts.
    /// Under `here`, a lookup counts a named other platform's receipt from any build its signature matches (spec s8).
    pub build: Option<String>,
    /// `None`: not asked; status and proof leave it so, since they do not look at the machine (spec s8).
    /// `Some(list)`: the run's outside state on this machine, in the check's declared order; a receipt whose
    /// `code.outside` differs from the list whole (order included) is refused, except a named other platform's under
    /// `here`: the newest receipt still governs and answers only where its outside state matches (spec s8). A check
    /// with no outside inputs asks `Some(vec![])`, which a receipt with none matches; a receipt with no outside
    /// states, for a check that declares inputs, does not match.
    pub outside: Option<Vec<OutsideEntry>>,
    /// `None`: not asked; `ccjin proven` leaves it so, since it does not look at the values, and so does `--anywhere`,
    /// which takes any recorded values (spec s8). `ccjin run` and `status` ask with `Some(map)`: each variable the
    /// check names in `caller_env` now and its value's hash on this machine (`caller_env_hash`, `None` where unset). A
    /// receipt whose `code.caller_env` differs from the map whole (names or values) is refused, except a named other
    /// platform's under `here`, judged as recorded: the newest receipt still governs and answers only where the
    /// caller's values match (spec s8).
    pub caller_env: Option<BTreeMap<String, Option<String>>>,
}
