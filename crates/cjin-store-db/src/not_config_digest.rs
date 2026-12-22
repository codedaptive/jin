use super::CONFIG_DIGEST;
use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};

pub(super) fn not_config_digest() -> StoragePredicate {
    StoragePredicate::Neq(Column::new("receipt_caller_env", "name"), TypedValue::Text(CONFIG_DIGEST.into()))
}
