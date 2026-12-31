use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Text};
use cjin_store::{Unread, UnreadKind};

pub(crate) fn unread_receipt(row: &StorageRow, id: &str, reason: &str) -> Unmet {
    let name = ["node", "level", "code"].map(|column| match row.get(column) {
        Some(Text(text)) => text.as_str(),
        _ => "?",
    }).join(" ");
    Unmet {
        key: vec![Some(Text("receipts".into())), row.get(id).cloned()],
        unread: Unread { kind: UnreadKind::Receipt, name, reason: reason.into() },
    }
}

#[cfg(test)]
#[path = "unread_receipt_tests.rs"]
mod tests;
