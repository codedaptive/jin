use super::unmet::Unmet;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::Text};
use cjin_store::{Unread, UnreadKind};

pub(super) fn unread_hold(row: &StorageRow, reason: &str) -> Unmet {
    let name = ["holder", "name", "what"].map(|column| match row.get(column) {
        Some(Text(text)) => text.as_str(),
        _ => "?",
    }).join(" ");
    let identity = ["holder", "name", "what", "id"].map(|column| row.get(column).cloned());
    Unmet {
        key: [Some(Text("holds".into()))].into_iter().chain(identity).collect(),
        unread: Unread { kind: UnreadKind::Hold, name, reason: reason.into() },
    }
}
