use super::Unmet;
use ccsrv_db::persistence_kit::TypedValue::{self, Text};
use cjin_store::{Unread, UnreadKind};

pub(crate) fn unread_input(table: &str, identity: Vec<Option<TypedValue>>, test: &str, reason: &str) -> Unmet {
    Unmet {
        key: [Some(Text("inputs".into())), Some(Text(table.into()))].into_iter().chain(identity).collect(),
        unread: Unread { kind: UnreadKind::InputRecord, name: test.into(), reason: reason.into() },
    }
}

#[cfg(test)]
#[path = "unread_input_tests.rs"]
mod tests;
