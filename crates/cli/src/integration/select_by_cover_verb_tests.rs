use super::scratch_repo::Scratch;
use super::shell_words::shell_words;
#[cfg(unix)]
use super::wuji_child::wuji_child;

fn fixture() -> Scratch {
    let repo = Scratch::repo();
    let run = shell_words("exit 0", "exit 0");
    repo.write("jin.toml", &format!(r#"
[[check]]
id = "a"
kind = "command"
run = {run:?}
covers = ["crates/a"]

[[check]]
id = "b"
kind = "command"
run = {run:?}
covers = ["crates/b"]

[[check]]
id = "a-also"
kind = "command"
run = {run:?}
covers = ["docs"]
also = ["crates/a/src/lib.rs"]

[[check]]
id = "whole"
kind = "command"
run = {run:?}
"#));
    repo.write("crates/b/jin.toml", &format!(r#"
[[check]]
id = "b-local"
kind = "command"
run = {run:?}
"#));
    for path in ["crates/a/src/lib.rs", "crates/b/src/lib.rs", "docs/readme.txt"] {
        repo.write(path, "tracked\n");
    }
    repo.commit("selection fixture");
    repo.write("scratch.txt", "untracked\n");
    repo
}

#[test]
fn verbs_select_checks_by_tracked_cover() {
    let cases: [(&str, &str, &[&str], u8); 7] = [
        ("run", "crates/a", &["a", "a-also"], 0),
        ("run", "crates/a/src/lib.rs", &["a", "a-also"], 0),
        ("run", "crates", &["a", "a-also", "b", "b-local"], 0),
        ("run", "b", &["b"], 0),
        ("run", "crates/missing", &[], 2),
        ("run", "scratch.txt", &[], 2),
        ("status", "crates/b", &["b", "b-local"], 6),
    ];
    let mut failures = Vec::new();
    for (verb, selector, expected_ids, expected_code) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = fixture();
            let (code, out, err) = repo.run(&[verb, selector, "--json"]);
            let json: serde_json::Value = serde_json::from_str(&out).unwrap();
            let mut ids: Vec<_> = json["checks"].as_array().unwrap().iter()
                .map(|check| check["id"].as_str().unwrap()).collect();
            ids.sort_unstable();
            assert_eq!(ids, expected_ids, "{verb} {selector}: {out} {err}");
            assert_eq!(code, expected_code, "{verb} {selector}: {out} {err}");
        });
        if result.is_err() { failures.push((verb, selector)); }
    }
    assert!(failures.is_empty(), "selection cases failed: {failures:?}");
}

// Not on Windows: its fix follows the PATH wuji_child sets, made of symlinks.
#[cfg(unix)]
#[test]
fn verbs_select_checks_by_left_out_cover() {
    let Some(wuji) = wuji_child("integration::select_by_cover_verb_tests::verbs_select_checks_by_left_out_cover") else {
        return;
    };
    let cases = [("run", 2), ("status", 6)];
    let mut failures = Vec::new();
    for (verb, expected_code) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = fixture();
            let path = "crates/b/src/lib.rs";
            let output = repo.git(&["sparse-checkout", "set", "--no-cone", "/*", "!/crates/b/src/lib.rs"]);
            assert_eq!(output.code, Some(0), "{output:?}");
            assert!(!repo.0.join(path).exists());
            assert!(repo.0.join("crates/b/jin.toml").exists());
            let (code, out, err) = repo.run(&[verb, path, "--json"]);
            let json: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(code, expected_code, "{verb} {path}: {out} {err}");
            match verb {
                "run" => {
                    assert_eq!(json["verb"], "run");
                    assert_eq!(json["error"], "not checked out");
                    // crates/b/src tracks only lib.rs, so the refusal names the folder once.
                    assert_eq!(json["paths"], serde_json::json!(["crates/b/src"]));
                    assert_eq!(json["checks_by_path"]["crates/b/src"], serde_json::json!(["b"]));
                    assert!(json.get("check").is_none());
                    assert!(json.get("path").is_none());
                    assert_eq!(json["exit"], 2);
                    assert!(json.get("checks").is_none());
                    let next = json["next"].as_str().unwrap();
                    let fix = if wuji { "ccwuji need" } else { "git sparse-checkout add" };
                    assert_eq!(next, format!("{fix} crates/b/src"));
                    assert!(!repo.0.join(".jin").exists());
                }
                "status" => {
                    let ids: Vec<_> = json["checks"].as_array().unwrap().iter()
                        .map(|check| check["id"].as_str().unwrap()).collect();
                    assert_eq!(ids, ["b"], "{verb} {path}: {out} {err}");
                }
                _ => unreachable!(),
            }
        });
        if result.is_err() { failures.push(verb); }
    }
    assert!(failures.is_empty(), "selection cases failed: {failures:?}");
}
