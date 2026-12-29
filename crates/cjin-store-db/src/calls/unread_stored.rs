use super::Unmet;
use ccsrv_db::persistence_kit::TypedValue::{self, Text};
use cjin_store::{Unread, UnreadKind};

pub(crate) fn unread_stored(table: &str, identity: Vec<Option<TypedValue>>, owner: &str, meaning: &'static str, reason: &str) -> Unmet {
    Unmet {
        key: [Some(Text("stored".into())), Some(Text(table.into()))].into_iter().chain(identity).collect(),
        unread: Unread { kind: UnreadKind::StoredRecord { meaning }, name: owner.into(), reason: reason.into() },
    }
}

#[cfg(test)]
#[path = "unread_stored_tests.rs"]
mod tests;
