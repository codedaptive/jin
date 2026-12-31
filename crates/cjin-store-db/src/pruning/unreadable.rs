use ccsrv_db::persistence_kit::TypedValue;

pub(super) struct Unreadable {
    pub(super) id: Option<TypedValue>,
    pub(super) serial: Option<TypedValue>,
    pub(super) reason: String,
}
