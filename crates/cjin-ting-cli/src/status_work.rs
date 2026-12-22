use cjin_ting::NotYetWhy;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StatusWork {
    Busy(NotYetWhy),
    Idle,
    Failed,
}
