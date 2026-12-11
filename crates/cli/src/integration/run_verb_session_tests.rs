use super::publish_receipt::publish_receipt;
use super::run_verb_support_tests::invoke_in;
use super::scratch_repo::{Scratch, CHECK};

#[test]
fn run_main_counts_once_per_folder_without_session_and_separately_per_session() {
    for no_session in [None, Some("")] {
        let repo = Scratch::fixture();
        let home = Scratch::new();
        let id = publish_receipt(&repo.0, CHECK, receipts::Verdict::Proven, &[]);
        let log = home.0.join(".local/state/ccjin/savings.jsonl");
        for (session, counted, lines) in [
            (no_session, true, 1),
            (no_session, false, 1),
            (Some("s"), true, 2),
            (Some("s"), false, 2),
        ] {
            let (code, out, err) = invoke_in(&repo, &home, &["run", "--json"], session);
            assert_eq!(code, 0, "{session:?}: {out} {err}");
            let value: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["checks"][0]["answered"], true, "{out}");
            assert_eq!(value["checks"][0]["receipt"], id, "{out}");
            assert_eq!(value.get("saved").is_some(), counted, "{session:?}: {out}");
            assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), lines, "{session:?}");
        }
    }
}

#[test]
fn run_main_counts_a_receipt_once_per_session() {
    let repo = Scratch::fixture();
    let home = Scratch::new();
    let id = publish_receipt(&repo.0, CHECK, receipts::Verdict::Proven, &[]);
    let log = home.0.join(".local/state/ccjin/savings.jsonl");
    for (session, counted, lines) in [("s1", true, 1), ("s1", false, 1), ("s2", true, 2)] {
        let (code, out, err) = invoke_in(&repo, &home, &["run", "--json"], Some(session));
        assert_eq!(code, 0, "{out} {err}");
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["checks"][0]["answered"], true, "{out}");
        assert_eq!(value["checks"][0]["receipt"], id, "{out}");
        if counted {
            assert_eq!(value["saved"]["runs"], 1, "{out}");
        } else {
            assert!(value.get("saved").is_none(), "{out}");
        }
        assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), lines);
    }
}

#[test]
fn run_main_saved_counted_contains_only_new_credits() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", "[[check]]\nid = \"alpha\"\nkind = \"command\"\nrun = \"git status\"\n\
                            [[check]]\nid = \"beta\"\nkind = \"command\"\nrun = \"git status\"\n");
    repo.add("jin.toml");

    let (code, out, err) = invoke_in(&repo, &home, &["run", "--json", "alpha"], Some("s1"));
    assert_eq!(code, 0, "{out} {err}");
    let first: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(first["saved"]["runs"], 1, "{out}");
    assert_eq!(first["saved"]["counted"].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(first["saved"]["counted"][0]["check"], "alpha", "{out}");
    let alpha_receipt = first["checks"][0]["receipt"].as_str().unwrap().to_owned();

    let (code, out, err) = invoke_in(&repo, &home, &["run", "--json"], Some("s1"));
    assert_eq!(code, 0, "{out} {err}");
    let both: serde_json::Value = serde_json::from_str(&out).unwrap();
    let checks = both["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2, "{out}");
    let alpha = checks.iter().find(|check| check["id"] == "alpha").unwrap();
    assert_eq!(alpha["answered"], true, "{out}");
    assert_eq!(alpha["receipt"], alpha_receipt, "{out}");
    assert_eq!(both["saved"]["runs"], 1, "{out}");
    assert_eq!(both["saved"]["counted"].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(both["saved"]["counted"][0]["check"], "beta", "{out}");
}
