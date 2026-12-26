use crate::{MissingHistory, Observation, Observed, RecordTime, UNREADABLE_INPUTS};

pub fn observed_history(
    mut unread: Vec<(RecordTime, String, String)>,
    mut readable: Vec<Observation>,
    inputs_lost: bool,
) -> Observed {
    if inputs_lost {
        unread.extend(readable.drain(..).map(|record| (record.time, record.id, UNREADABLE_INPUTS.into())));
    }
    readable.sort_by_key(|record| record.time);
    if unread.is_empty() {
        return Observed::Read(readable);
    }
    unread.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    Observed::Missing(MissingHistory {
        unread: unread.into_iter().map(|(_, id, reason)| (id, reason)).collect(),
        readable,
    })
}
