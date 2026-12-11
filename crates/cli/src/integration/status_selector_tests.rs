use super::run_verb_support_tests::invoke;
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

#[test]
fn status_names_the_unmatched_selector_in_next_step() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {:?}\n",
        shell_words("exit 0", "exit 0")
    ));
    repo.commit("check fixture");
    let (code, out, err) = invoke(&repo, &home, &["status", "typo"]);
    assert_eq!(code, 2, "{out} {err}");
    assert_eq!(out.lines().last(), Some("next: no check matches \"typo\": see ccjin checks"), "{out} {err}");
}
