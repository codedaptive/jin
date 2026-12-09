use serde::{Serialize, Serializer};

use super::receipt_mirror::ReceiptMirror;
use super::time_text::TimeText;
use super::{DurationWord, Durations, Receipt, TimePart};

/// Writes the receipt as `ReceiptMirror`, its tests with every count; without `durations` every time as it is; with
/// them, a time that is not measured is `null`.
impl Serialize for Receipt {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let receipt = self.clone();
        ReceiptMirror {
            id: receipt.id,
            check: receipt.check,
            code: receipt.code,
            platform: receipt.platform,
            tools: receipt.tools,
            machine: receipt.machine,
            outcome: receipt.outcome,
            tests: receipt.tests.into(),
            flaky: receipt.flaky,
            selection: receipt.selection,
            reach: receipt.reach,
            only: receipt.only,
            time: time_text(&receipt.time, receipt.durations.as_ref()),
            durations: receipt.durations,
            log: receipt.log,
            build: receipt.build,
            signature: receipt.signature,
        }
        .serialize(serializer)
    }
}

/// The time's text: each number kept only where its word, if any, is `measured`, and `null` otherwise.
fn time_text(time: &TimePart, durations: Option<&Durations>) -> TimeText {
    let measured = |word: fn(&Durations) -> DurationWord| durations.is_none_or(|d| word(d) == DurationWord::Measured);
    TimeText {
        started_ms: time.started_ms,
        wall_seconds: Some(measured(|d| d.wall).then_some(time.wall_seconds)),
        cpu_seconds: Some(measured(|d| d.cpu).then_some(time.cpu_seconds)),
        build_seconds: Some(time.build_seconds.filter(|_| measured(|d| d.build))),
        load: time.load,
    }
}
