// codechi:test zut
use super::launched_run;
use cjin_tracer::Traced;
use std::time::{Duration, Instant, SystemTime};

#[test]
fn the_end_is_the_observed_completion_not_the_time_it_is_recorded() {
    let started_monotonic = Instant::now();
    let recorded = (SystemTime::UNIX_EPOCH + Duration::from_secs(100), started_monotonic + Duration::from_secs(60));
    let observed = started_monotonic + Duration::from_secs(20);
    for (seen, end, ended_monotonic) in [
        (Some(started_monotonic), 40, started_monotonic),
        (Some(observed), 60, observed),
        (None, 100, recorded.1),
    ] {
        let ran = launched_run(&Traced { seen, ..Default::default() }, SystemTime::UNIX_EPOCH, started_monotonic, recorded);
        assert_eq!(
            (ran.started, ran.started_monotonic, ran.ended_at, ran.ended_monotonic),
            (SystemTime::UNIX_EPOCH, started_monotonic, SystemTime::UNIX_EPOCH + Duration::from_secs(end), ended_monotonic),
            "{seen:?}",
        );
    }
}
