use super::{DurationWord, Receipt};

/// Makes a receipt with `durations` agree with its words, as its text reads back: a wall or CPU time that is not
/// measured becomes 0.0, a build that is not measured loses its seconds, and a measured build with no seconds is
/// not observed. A receipt without `durations` is left as it is.
pub(super) fn normalise_times(receipt: &mut Receipt) {
    let Some(words) = &mut receipt.durations else { return };
    let time = &mut receipt.time;
    if words.wall != DurationWord::Measured {
        time.wall_seconds = 0.0;
    }
    if words.cpu != DurationWord::Measured {
        time.cpu_seconds = 0.0;
    }
    if words.build != DurationWord::Measured {
        time.build_seconds = None;
    } else if time.build_seconds.is_none() {
        words.build = DurationWord::NotObserved;
    }
}
