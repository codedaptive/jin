#[path = "unread_input.rs"]
mod unread_input;
pub(crate) use unread_input::unread_input;
#[path = "unread_stored.rs"]
mod unread_stored;
pub(crate) use unread_stored::unread_stored;
#[path = "left_as_it_is.rs"]
mod left_as_it_is;
pub(crate) use left_as_it_is::{BUILT_AGAIN, LEFT_AS_IT_IS, LISTED_AGAIN, MISSING, MISSING_BUILD_RECORD, NOT_SHOWN};
#[path = "prune_removed.rs"]
mod prune_removed;
pub(crate) use prune_removed::PRUNE_REMOVED;
#[path = "kept_result.rs"]
mod kept_result;
pub(crate) use kept_result::KEPT_RESULT;
#[path = "unread_result.rs"]
mod unread_result;
pub(crate) use unread_result::unread_result;
use ccsrv_db::persistence_kit::TypedValue;
use cjin_store::Unread;

pub(crate) struct Unmet {
    pub(crate) key: Vec<Option<TypedValue>>,
    pub(crate) unread: Unread,
}
