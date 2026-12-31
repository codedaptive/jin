use cjin_store::{LatestDuration, Newest, RecordTime, Registrations};

#[derive(Default)]
pub(super) struct LatestRegistration(Option<(RecordTime, Newest, Option<LatestDuration>)>);

impl LatestRegistration {
    pub(super) fn consider(&mut self, time: RecordTime, newest: Newest, duration: Result<Option<i64>, String>) {
        match &mut self.0 {
            Some((at, best, value)) if time == *at => {
                *value = Some(LatestDuration::Tied);
                if newest.usable().is_none() && (best.usable().is_some() || newest.key() < best.key()) {
                    *best = newest;
                }
            }
            Some((at, ..)) if time < *at => {}
            _ => {
                let value = duration.ok().map(|ms| ms.map_or(LatestDuration::Unmeasured, LatestDuration::Measured));
                self.0 = Some((time, newest, value));
            }
        }
    }

    pub(super) fn record_latest(self, out: &mut Registrations, test: &str) {
        let Some((_, newest, duration)) = self.0 else { return };
        match duration {
            Some(LatestDuration::Tied) if newest.usable().is_some() => {
                out.by_test.remove(test);
                return;
            }
            Some(LatestDuration::Measured(ms)) => { out.duration_ms.insert(test.into(), Some(ms)); }
            Some(LatestDuration::Unmeasured) => { out.duration_ms.insert(test.into(), None); }
            Some(LatestDuration::Tied) | None => {}
        }
        out.latest_key.insert(test.into(), newest);
    }
}
