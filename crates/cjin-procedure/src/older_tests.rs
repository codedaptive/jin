use crate::older::Older;
use cjin_rows::{Row, OUT, WT};
use cjin_runner::Chain;

#[test]
fn older_holds() {
    let manifest = Row::new(WT, "a/Cargo.toml", "new");
    let config = Row::new(OUT, "/home/.cargo/config.toml", "new");
    let both = Chain::Rows(vec![manifest.clone(), config.clone()]);
    let mut failures = Vec::new();
    for (label, chain, rows, passed, reached, expected) in [
        ("pass lacking nothing", &both, vec![manifest.clone(), config.clone()], Ok(true), "", true),
        ("unread outcome lacking nothing", &both, vec![manifest.clone(), config.clone()], Err("read".to_string()), "", true),
        ("failure lacking nothing", &both, vec![manifest.clone(), config.clone()], Ok(false), "a/Cargo.toml", true),
        ("pass lacking a row", &both, vec![manifest.clone()], Ok(true), "", false),
        ("failure lacking an unreached row", &both, vec![manifest.clone()], Ok(false), "a/Cargo.toml", true),
        ("failure lacking a reached row", &both, vec![manifest.clone()], Ok(false), "/home/.cargo/config.toml", false),
        ("unread outcome lacking a reached row", &both, vec![manifest.clone()], Err("read".into()), "/home/.cargo/config.toml", false),
        ("pass with another hash", &both, vec![Row::new(WT, "a/Cargo.toml", "old"), config], Ok(true), "", true),
        ("pass with the name under another kind", &Chain::Rows(vec![manifest]), vec![Row::new(OUT, "a/Cargo.toml", "new")], Ok(true), "", false),
        ("pass that cannot tell", &Chain::CannotTell, vec![], Ok(true), "", false),
        ("failure that cannot tell", &Chain::CannotTell, vec![], Ok(false), "", true),
        ("pass with no chain", &Chain::NoChain, vec![], Ok(true), "", true),
        ("unread outcome with no chain", &Chain::NoChain, vec![], Err("read".to_string()), "", true),
    ] {
        let actual = Older { chain, passed: &|| passed.clone(), reaches: &|row| row.name == reached }.holds(&rows);
        if actual != Ok(expected) {
            failures.push((label, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
