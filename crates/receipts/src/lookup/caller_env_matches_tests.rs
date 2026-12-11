use std::collections::BTreeMap;

use crate::receipt::Verdict;

use super::{caller_env_matches, fixture_receipt, Narrowing};

type Env = BTreeMap<String, Option<String>>;

fn env(values: &[(&str, Option<&str>)]) -> Env {
    values.iter().map(|(name, hash)| ((*name).to_owned(), hash.map(str::to_owned))).collect()
}

#[test]
fn caller_env_matches_only_the_asked_map_whole() {
    let a = env(&[("MODEL_DIR", Some("ba7816bf8f01cfea"))]);
    // Each row: case, the receipt's `caller_env`, the narrowing's `caller_env`, the answer.
    let rows: [(&str, Env, Option<Env>, bool); 9] = [
        ("not asked, receipt with values", a.clone(), None, true),
        ("not asked, receipt with none", Env::new(), None, true),
        ("equal maps", a.clone(), Some(a.clone()), true),
        ("value changed", a.clone(), Some(env(&[("MODEL_DIR", Some("e3b0c44298fc1c14"))])), false),
        ("unset to set", env(&[("MODEL_DIR", None)]), Some(a.clone()), false),
        ("set to unset", a.clone(), Some(env(&[("MODEL_DIR", None)])), false),
        ("newly named", Env::new(), Some(a.clone()), false),
        ("name dropped", env(&[("MODEL_DIR", Some("ba7816bf8f01cfea")), ("DATA_DIR", None)]), Some(a.clone()), false),
        ("both empty", Env::new(), Some(Env::new()), true),
    ];
    for (case, recorded, asked, want) in rows {
        let mut receipt = fixture_receipt("r1", "linux-x86_64", 10, Verdict::Proven);
        receipt.code.caller_env = recorded;
        let narrowing = Narrowing { caller_env: asked, ..Default::default() };
        assert_eq!(caller_env_matches(&receipt, &narrowing), want, "{case}");
    }
}
