// codechi:test zut
use super::launched_run;
use cjin_tracer::Traced;
use std::time::{Duration, Instant, SystemTime};

#[test]
fn the_end_is_the_observed_completion_not_the_time_it_is_recorded() {
    let started_monotonic = Instant::now();
    let recorded = (SystemTime::UNIX_EPOCH + Duration::from_secs(100), started_monotonic + Duration::from_secs(60));
    for (seen, end) in [(Some(started_monotonic), 40), (None, 100)] {
        let ran = launched_run(&Traced { seen, ..Default::default() }, SystemTime::UNIX_EPOCH, started_monotonic, recorded);
        assert_eq!(
            (ran.started, ran.started_monotonic, ran.ended_at),
            (SystemTime::UNIX_EPOCH, started_monotonic, SystemTime::UNIX_EPOCH + Duration::from_secs(end)),
            "{seen:?}",
        );
    }
}
