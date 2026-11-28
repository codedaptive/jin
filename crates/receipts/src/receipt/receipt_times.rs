use super::{DurationWord, Durations, Receipt, TimeAnswer};

/// The receipt's wall, CPU and build times. A receipt without `durations` answers its numbers as measured, and a
/// build with no seconds as not observed. With `durations`, each word answers; a measured word carries its number
/// from `time`, and a measured build with no seconds answers not observed.
pub fn receipt_times(receipt: &Receipt) -> Durations<TimeAnswer> {
    let time = &receipt.time;
    let Some(words) = &receipt.durations else {
        return Durations {
            wall: TimeAnswer::Measured(time.wall_seconds),
            cpu: TimeAnswer::Measured(time.cpu_seconds),
            build: time.build_seconds.map_or(TimeAnswer::NotObserved, TimeAnswer::Measured),
        };
    };
    Durations {
        wall: answer(words.wall, Some(time.wall_seconds)),
        cpu: answer(words.cpu, Some(time.cpu_seconds)),
        build: answer(words.build, time.build_seconds),
    }
}

fn answer(word: DurationWord, seconds: Option<f64>) -> TimeAnswer {
    match (word, seconds) {
        (DurationWord::Measured, Some(seconds)) => TimeAnswer::Measured(seconds),
        (DurationWord::Measured, None) | (DurationWord::NotObserved, _) => TimeAnswer::NotObserved,
        (DurationWord::Pending, _) => TimeAnswer::Pending,
        (DurationWord::NotApplicable, _) => TimeAnswer::NotApplicable,
        (DurationWord::InvalidOrder, _) => TimeAnswer::InvalidOrder,
    }
}
