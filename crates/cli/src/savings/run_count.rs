/// One run's share of the raw-output baseline: a run this call made, or a receipt that answered a check instead.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunCount {
    /// The id of the check the run or receipt is for.
    pub check: String,
    /// Characters of the run's raw output; for an answered check, the length of its receipt's log.
    pub chars: u64,
    /// When the receipted run started, in milliseconds since the epoch.
    pub started_ms: u64,
    /// The run's wall seconds when its receipt measured them; None when the receipt says the wall was not measured.
    /// For an answered check, the time this call saved by not running it again.
    pub wall_seconds: Option<f64>,
    /// True when this call ran the check; false when a receipt answered it.
    pub ran: bool,
    /// The id of the receipt the run wrote or that answered; the session ledger's key with the check id.
    pub receipt: String,
}
