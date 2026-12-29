use super::env_digest_rewritten::env_digest_rewritten;
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::TypedValue;
use cjin_rows::{Row, ABSENT, ENV};

pub(super) fn env_block_notices(
    table: &str, identity: &[Option<TypedValue>], owner: &str, rows: &[Row], notices: &mut Vec<Unmet>,
) -> bool {
    let mut has_env = false;
    for (position, row) in (0_i64..).zip(rows).filter(|(_, row)| row.kind == ENV) {
        has_env = true;
        if row.hash == ABSENT {
            continue;
        }
        let mut key = identity.to_vec();
        key.push(Some(TypedValue::Int(position)));
        notices.push(env_digest_rewritten(table, key, owner, Some(&row.name)));
    }
    has_env
}

#[cfg(test)]
#[path = "env_block_notices_tests.rs"]
mod tests;
