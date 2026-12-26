use ccsrv_db::persistence_kit::TypedValue;
use cjin_store::Unread;

pub(crate) struct Unmet {
    pub(crate) key: Vec<Option<TypedValue>>,
    pub(crate) unread: Unread,
}
