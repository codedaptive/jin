//! RunInputs: what a receipt needs from the machine and the run besides the check and the run's own result.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use std::collections::BTreeMap;

use receipts::{RunScope, ScrubContext};

/// The facts of one run that come from outside the check and `runners::CheckRun`, gathered by the caller so
/// `receipt_from_run` reads no clock, no disk and no program.
#[derive(Debug, Clone)]
pub struct RunInputs {
    /// What kind of run it was: whole, `--failed`, with no check file, or a `ccjin reproduce` of code that is not the
    /// folder's own.
    pub scope: RunScope,
    /// When the run started, in milliseconds since the Unix epoch.
    pub started_ms: u64,
    /// `<os>-<arch>`, as `receipts::current_platform` gives it.
    pub platform: String,
    /// The machine's label, as `receipts::machine_label` gives it.
    pub machine: String,
    /// Each tool the run used and its version.
    pub tools: BTreeMap<String, String>,
    /// The commit the folder stood on, when it could be read.
    pub commit: Option<String>,
    /// Whether the folder was clean, when it could be told.
    pub clean: Option<bool>,
    /// Whether the run was sealed (`--sealed`).
    pub sealed: bool,
    /// The hash of the earlier list of test names this run was compared with; `None` when there was none.
    pub earlier_list: Option<String>,
    /// The ids of the disputed receipts this run settles (spec s9, `replaces`); empty for any other run.
    pub replaces: Vec<String>,
    /// The named numbers a measure's run printed (spec s15), in the order the check names them; empty for any other
    /// run.
    pub numbers: Vec<receipts::Number>,
    /// The run's whole output, as its log holds it.
    pub log: Vec<u8>,
    /// What the scrub takes out of the receipt before it is sealed.
    pub scrub: ScrubContext,
}
