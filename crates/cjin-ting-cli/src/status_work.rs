use crate::catch_up_by::CatchUpBy;
use cjin_ting::NotYetWhy;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StatusWork {
    Busy(NotYetWhy),
    Stale(CatchUpBy),
    Unread,
    Idle,
    Failed,
}
