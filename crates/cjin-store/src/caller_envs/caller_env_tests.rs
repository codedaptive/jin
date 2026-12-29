// codechi:test zut
use crate::{caller_env, CallerEnv, CallerEnvValue};
use cjin_rows::Row;

fn row(kind: &str, name: &str, hash: &str) -> Row {
    Row { kind: kind.into(), name: name.into(), hash: hash.into() }
}

fn env(pairs: &[(&str, CallerEnvValue)]) -> CallerEnv {
    pairs.iter().map(|(name, value)| (name.to_string(), value.clone())).collect()
}

#[test]
fn caller_env_reads_env_rows() {
    let digest = |d: &str| CallerEnvValue::Digest(d.into());
    let cases: Vec<(&str, Vec<Row>, CallerEnv)> = vec![
        ("no rows", vec![], env(&[])),
        ("only other kinds", vec![row("wt", "a.rs", "abc"), row("out", "/x", "1")], env(&[])),
        ("unset marker", vec![row("env", "DB", "unset")], env(&[("DB", CallerEnvValue::Unset)])),
        ("empty value's digest is not unset", vec![row("env", "DB", "e3b0c442")], env(&[("DB", digest("e3b0c442"))])),
        ("raw dash is a value", vec![row("env", "DB", "-")], env(&[("DB", digest("-"))])),
        ("several, others ignored", vec![row("env", "A", "unset"), row("wt", "A", "f"), row("env", "B", "9f86d081")],
            env(&[("A", CallerEnvValue::Unset), ("B", digest("9f86d081"))])),
    ];
    for (label, rows, want) in cases {
        assert_eq!(caller_env(&rows), want, "{label}");
    }
}
