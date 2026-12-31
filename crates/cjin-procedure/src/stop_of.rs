use crate::stop::Stop;

impl Stop {
    pub(crate) fn of(error: &str) -> Option<Stop> {
        if cjin_runner::ended_by_stop(error) {
            return Some(Self::Told);
        }
        cjin_runner::at_bound(error).then_some(Self::Bound)
    }
}
