use std::collections::BTreeMap;

use crate::receipt::Verdict;

use super::{differing_caller_env, fixture_receipt};

type Env = BTreeMap<String, Option<String>>;

const HASH_A: &str = "ba7816bf8f01cfea";
const HASH_B: &str = "e3b0c44298fc1c14";

fn env(values: &[(&str, Option<&str>)]) -> Env {
    values.iter().map(|(name, hash)| ((*name).to_owned(), hash.map(str::to_owned))).collect()
}

#[test]
fn differing_caller_env_names_each_variable_that_differs() {
    let a = env(&[("MODEL_DIR", Some(HASH_A))]);
    // Each row: case, the receipt's `caller_env`, the caller's values, the names reported.
    let rows: [(&str, Env, Env, &[&str]); 7] = [
        ("matching", a.clone(), a.clone(), &[]),
        ("value changed", a.clone(), env(&[("MODEL_DIR", Some(HASH_B))]), &["MODEL_DIR"]),
        ("unset to set", env(&[("MODEL_DIR", None)]), a.clone(), &["MODEL_DIR"]),
        ("set to unset", a.clone(), env(&[("MODEL_DIR", None)]), &["MODEL_DIR"]),
        ("newly named", Env::new(), a.clone(), &["MODEL_DIR"]),
        ("name dropped", env(&[("MODEL_DIR", Some(HASH_A)), ("DATA_DIR", Some(HASH_B))]), a.clone(), &["DATA_DIR"]),
        (
            "two differ, one same",
            env(&[("ZED", Some(HASH_A)), ("MODEL_DIR", Some(HASH_A)), ("SAME", Some(HASH_B))]),
            env(&[("ZED", Some(HASH_B)), ("MODEL_DIR", None), ("SAME", Some(HASH_B))]),
            &["MODEL_DIR", "ZED"],
        ),
    ];
    for (case, recorded, asked, want) in rows {
        let mut receipt = fixture_receipt("r1", "linux-x86_64", 10, Verdict::Proven);
        receipt.code.caller_env = recorded;
        let names = differing_caller_env(&receipt, &asked);
        assert_eq!(names, want, "{case}");
        assert!(names.iter().all(|name| !name.contains(HASH_A) && !name.contains(HASH_B)), "{case}: {names:?}");
    }
}
