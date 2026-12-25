// codechi:test zut
use crate::claimed_files::claimed_files;
use cjin_rows::{Row, CLAIM, NODE, WT};

#[test]
fn claimed_files_joins_its_three_sources() {
    let claim = |name: &str| Row::new(CLAIM, name, "1");
    for (label, reaching, newest, changed, late, expected) in [
        ("nothing", vec![], vec![], vec![], true, vec![]),
        ("reaching alone", vec!["a/lib.rs"], vec![], vec![], false, vec!["a/lib.rs"]),
        ("claim rows alone", vec![], vec![claim("a/old.rs"), Row::new(WT, "a/read.rs", "1"), Row::new(NODE, "zone:a", "1")],
            vec![], false, vec!["a/old.rs"]),
        ("changed file read late", vec![], vec![], vec!["a/Cargo.toml"], true, vec!["a/Cargo.toml"]),
        ("changed file not read late", vec![], vec![], vec!["a/Cargo.toml"], false, vec![]),
        ("each file once", vec!["a/lib.rs", "a/Cargo.toml"], vec![claim("a/lib.rs"), claim("a/old.rs")],
            vec!["a/Cargo.toml", "a/old.rs"], true, vec!["a/Cargo.toml", "a/lib.rs", "a/old.rs"]),
    ] {
        let reaching: Vec<String> = reaching.into_iter().map(String::from).collect();
        let changed: Vec<String> = changed.into_iter().map(String::from).collect();
        let claimed: Vec<String> = claimed_files(reaching, &newest, &changed, &|_| late).into_iter().collect();
        assert_eq!(claimed, expected, "{label}");
    }
}
