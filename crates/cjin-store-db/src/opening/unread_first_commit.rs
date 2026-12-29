use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use ccsrv_db::persistence_kit::TypedValue;

pub(super) fn unread_first_commit(reason: &str) -> Unmet {
    unread_stored("store_identity", vec![Some(TypedValue::Int(0))], "the store's first commit", LEFT_AS_IT_IS, reason)
}
