use super::seen_kind::Seen;
use cjin_ting::NotReady;

pub(crate) fn ready_fits(seen: Seen, answer: &Result<(), NotReady>) -> bool {
    matches!(
        (seen, answer),
        (Seen::Unknown, Err(_))
            | (Seen::NoIndex, Err(NotReady::NoIndex))
            | (Seen::Unreadable, Err(NotReady::Incomplete(_)))
            | (Seen::Building, Err(NotReady::NotYet(_)))
            | (Seen::Stale, Err(NotReady::Stale(_)))
            | (Seen::StaleIncomplete, Err(NotReady::Stale(_) | NotReady::Incomplete(_)))
            | (Seen::IncompleteIdle, Err(NotReady::Incomplete(_)))
            | (Seen::Failed, Err(NotReady::Failed(_)))
            | (Seen::Complete, Ok(()))
    )
}
