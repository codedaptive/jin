use crate::calls::unmet::{unread_stored, Unmet};
use ccsrv_db::persistence_kit::TypedValue;
use cjin_store::UnreadKind;

const REPLACED: &str = "its value is replaced by its digest.";

pub(super) fn env_digest_rewritten(
    table: &str, identity: Vec<Option<TypedValue>>, owner: &str, variable: Option<&str>,
) -> Unmet {
    let reason = if variable.is_some() { REPLACED } else { "its name cannot be read" };
    let mut notice = unread_stored(table, identity, owner, REPLACED, reason);
    if let Some(variable) = variable {
        notice.unread.kind = UnreadKind::EnvDigestRewritten { variable: variable.into() };
    }
    notice
}

#[cfg(test)]
#[path = "env_digest_rewritten_tests.rs"]
mod tests;
