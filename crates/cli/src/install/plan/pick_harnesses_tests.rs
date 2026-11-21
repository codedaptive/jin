use super::pick_harnesses;
use crate::install::Harness;

const BOTH: [Harness; 2] = [Harness::Claude, Harness::Cursor];
const PROMPT: &str = "Wire the tensile skill into which harnesses?\n  1. claude\n  2. cursor\n\
                      Numbers or names, separated by commas; all; or Enter for none: ";

fn answer(input: &str) -> (Vec<Harness>, String) {
    let mut out = Vec::new();
    let chosen = pick_harnesses(&BOTH, &mut input.as_bytes(), &mut out);
    (chosen, String::from_utf8(out).unwrap())
}

#[test]
fn each_good_answer_after_the_numbered_prompt() {
    let rows = [
        ("\n", vec![]),
        ("   \n", vec![]),
        ("", vec![]),
        ("all\n", BOTH.to_vec()),
        ("2\n", vec![Harness::Cursor]),
        ("2, 1\n", vec![Harness::Cursor, Harness::Claude]),
        ("cursor,1,2,claude\n", vec![Harness::Cursor, Harness::Claude]),
    ];
    for (input, want) in rows {
        assert_eq!(answer(input), (want, PROMPT.to_string()), "{input:?}");
    }
}

#[test]
fn a_bad_token_is_none_and_names_the_token() {
    for (input, token) in [("3\n", "3"), ("0\n", "0"), ("1,vscode\n", "vscode"), ("codex\n", "codex"), ("1,\n", "")] {
        let out = format!("{PROMPT}'{token}' is not one of the choices; no harness wired\n");
        assert_eq!(answer(input), (vec![], out), "{input:?}");
    }
}
