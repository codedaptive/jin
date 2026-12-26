use crate::catch_up_by::CatchUpBy;
use cjin_ting::NotYetWhy;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum StatusWork {
    Busy(NotYetWhy),
    Stale(CatchUpBy, String),
    Unread,
    Idle,
    Failed,
}
