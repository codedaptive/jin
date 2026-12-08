use serde::de::Error;
use serde::{Deserialize, Deserializer};

use super::receipt_mirror::ReceiptMirror;
use super::time_text::TimeText;
use super::{DurationWord, Durations, Receipt, TimePart};

/// Reads what `Serialize for Receipt` writes, refusing a `time` that disagrees with `durations`: without them
/// `time.wall_seconds` and `time.cpu_seconds` must be numbers and `time.build_seconds` may be a number, `null` or
/// absent; with them each of the three keys must be there, a measured time with its number and a time that is not
/// measured with `null`. A wall or CPU time that is not measured reads as 0.0 and a build that is not measured as
/// `None`, as `normalise_times` leaves them. It refuses a `tests` whose counts disagree with `tests.not_counted`
/// (`TestsText::into_part`): not counted, it has none of `passed`, `failed` and `skipped` and reads zeros there;
/// counted, it has all three.
impl<'de> Deserialize<'de> for Receipt {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mirror = ReceiptMirror::deserialize(deserializer)?;
        let tests = mirror.tests.into_part().map_err(D::Error::custom)?;
        let time = time_part(mirror.time, mirror.durations.as_ref()).map_err(D::Error::custom)?;
        Ok(Receipt {
            id: mirror.id,
            check: mirror.check,
            code: mirror.code,
            platform: mirror.platform,
            tools: mirror.tools,
            machine: mirror.machine,
            outcome: mirror.outcome,
            tests,
            flaky: mirror.flaky,
            selection: mirror.selection,
            reach: mirror.reach,
            only: mirror.only,
            time,
            durations: mirror.durations,
            log: mirror.log,
            build: mirror.build,
            signature: mirror.signature,
        })
    }
}

/// The receipt's times from their text and words, or the message naming the key that disagrees.
fn time_part(text: TimeText, durations: Option<&Durations>) -> Result<TimePart, String> {
    let (wall_seconds, cpu_seconds, build_seconds) = match durations {
        None => (
            required("time.wall_seconds", text.wall_seconds.flatten())?,
            required("time.cpu_seconds", text.cpu_seconds.flatten())?,
            text.build_seconds.flatten(),
        ),
        Some(words) => (
            worded("time.wall_seconds", words.wall, text.wall_seconds)?.unwrap_or(0.0),
            worded("time.cpu_seconds", words.cpu, text.cpu_seconds)?.unwrap_or(0.0),
            worded("time.build_seconds", words.build, text.build_seconds)?,
        ),
    };
    Ok(TimePart { started_ms: text.started_ms, wall_seconds, cpu_seconds, build_seconds, load: text.load })
}

fn required(key: &str, number: Option<f64>) -> Result<f64, String> {
    number.ok_or_else(|| format!("{key} is missing or null and there are no durations"))
}

/// The number for a time with a word: its key always there, a number exactly when the word is `measured`.
fn worded(key: &str, word: DurationWord, text: Option<Option<f64>>) -> Result<Option<f64>, String> {
    let number = text.ok_or_else(|| format!("{key} is missing and there are durations"))?;
    match (word == DurationWord::Measured, number) {
        (true, None) => Err(format!("{key} is null for a measured time")),
        (false, Some(_)) => Err(format!("{key} has a number for a time that is not measured")),
        (_, number) => Ok(number),
    }
}
