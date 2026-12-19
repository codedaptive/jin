use crate::{CallerEnv, CallerEnvValue, UNSET};
use cjin_rows::{Row, ENV};

pub fn caller_env(rows: &[Row]) -> CallerEnv {
    rows.iter().filter(|row| row.kind == ENV).map(|row| {
        let value = if row.hash == UNSET { CallerEnvValue::Unset } else { CallerEnvValue::Digest(row.hash.clone()) };
        (row.name.clone(), value)
    }).collect()
}
