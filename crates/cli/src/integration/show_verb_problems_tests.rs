use super::reproduce_verb_support_tests::{check, invoke};
use super::scratch_repo::Scratch;

#[test]
fn show_verb_check_refuses_check_file_problems() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &format!("{}\n{}", check(), check()));
    repo.commit("duplicate check");
    let (code, out, err) = invoke(&repo, &home, &["show", "speed", "--json"]);
    assert_eq!(code, 2, "{out} {err}");
    let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(!answer["problems"].as_array().unwrap().is_empty(), "{out}");
}
