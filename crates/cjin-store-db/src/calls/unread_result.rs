use super::Unmet;
use ccsrv_db::persistence_kit::TypedValue::{self, Int, Text};
use cjin_store::{Unread, UnreadKind};

pub(crate) fn unread_result(
    id: Option<TypedValue>, serial: Option<TypedValue>, test: &str, meaning: &'static str, reason: &str,
) -> Unmet {
    let raw_id = match &id {
        Some(Text(id)) => Some(id.clone()),
        _ => None,
    };
    let raw_serial = match &serial {
        Some(Int(serial)) => Some(*serial),
        _ => None,
    };
    let name = if test.is_empty() { "the store's results" } else { test };
    Unmet {
        key: vec![Some(Text("result".into())), id, serial],
        unread: Unread {
            kind: UnreadKind::ResultRecord { id: raw_id, serial: raw_serial, meaning },
            name: name.into(),
            reason: reason.into(),
        },
    }
}

#[cfg(test)]
#[path = "unread_result_tests.rs"]
mod tests;
