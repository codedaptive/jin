use super::env_digest_rewritten::env_digest_rewritten;
use super::env_rewrite_notice::NORMALIZED;
use super::escape_env_variable::escape_env_variable;
use crate::calls::unmet::{unread_stored, Unmet};
use ccsrv_db::persistence_kit::TypedValue;
use cjin_rows::{Row, ABSENT, ENV};

pub(super) fn env_block_notices(
    table: &str, identity: &[Option<TypedValue>], owner: &str, rows: &[Row], normalize_absent: bool,
    notices: &mut Vec<Unmet>,
) {
    for (position, row) in (0_i64..).zip(rows).filter(|(_, row)| row.kind == ENV) {
        let absent = row.hash == ABSENT;
        if absent && !normalize_absent {
            continue;
        }
        let mut key = identity.to_vec();
        key.push(Some(TypedValue::Int(position)));
        notices.push(if absent {
            unread_stored(table, key, owner, NORMALIZED, &escape_env_variable(&row.name))
        } else {
            env_digest_rewritten(table, key, owner, Some(&row.name))
        });
    }
}

#[cfg(test)]
#[path = "env_block_notices_tests.rs"]
mod tests;
