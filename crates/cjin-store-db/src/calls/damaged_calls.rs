use super::newest_calls::newest_calls;
use super::readable_call::readable_call;
use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::DbError;
use cjin_store::{Unread, UnreadKind};
use std::collections::BTreeSet;

pub(super) fn damaged_calls(store: &dyn RowStore, unread: &mut Vec<Unmet>) -> Result<BTreeSet<String>, DbError> {
    let mut damaged = BTreeSet::new();
    for row in newest_calls(store)? {
        if let (Some(TypedValue::Int(id)), Err(reason)) = (row.get("id"), readable_call(&row)) {
            unread.push(Unmet {
                key: vec![Some(TypedValue::Text("calls".into())), row.get("id").cloned()],
                unread: Unread { kind: UnreadKind::CallRecord, name: id.to_string(), reason },
            });
            damaged.insert(id.to_string());
        }
    }
    Ok(damaged)
}
