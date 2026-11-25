//! Item 7: a failing check exits 1 and lists each failing test with its place and its message (spec s5: one line
//! holding the place and the test name, the message on the lines under it).
use crate::support::{ccjin, new_repo, run_case};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

/// Two failing tests; their panics are on lines 5 and 10 of src/lib.rs, which the case looks for.
const LIB: &str = r#"#[cfg(test)]
mod tests {
    #[test]
    fn t_seven_a() {
        panic!("ACCEPT-SEVEN-A");
    }

    #[test]
    fn t_seven_b() {
        panic!("ACCEPT-SEVEN-B");
    }
}
"#;

/// Each failing test: its name, the place of its panic and its message.
const FAILURES: [(&str, &str, &str); 2] =
    [("t_seven_a", "src/lib.rs:5", "ACCEPT-SEVEN-A"), ("t_seven_b", "src/lib.rs:10", "ACCEPT-SEVEN-B")];

#[test]
#[ignore = "acceptance: make accept"]
fn item_07_a_failing_check_lists_each_failure() {
    run_case(7, |w, c| {
        let repo = new_repo(w, "seven", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(1), &format!("ccjin run exits 1 (a test failed), saw {}", ran.shown()));
        let lines: Vec<&str> = ran.stdout.lines().collect();
        for (name, place, message) in FAILURES {
            let head = lines.iter().position(|line| line.contains(name) && names_place(line, place));
            c.check(head.is_some(), &format!("a stdout line holds {name} with its place {place}, saw {}", ran.shown()));
            let Some(at) = head else { continue };
            let block = failure_block(&lines, at, place);
            c.check(block.contains(message), &format!("{name}'s block gives its message {message}, saw block:\n{block}"));
        }
    });
}

/// The lines from the failing test's line at `at` up to the next line naming another failing test's place, or the end.
fn failure_block(lines: &[&str], at: usize, own_place: &str) -> String {
    let names_other = |line: &&str| FAILURES.iter().any(|(_, place, _)| *place != own_place && names_place(line, place));
    let end = lines[at + 1..].iter().position(names_other).map_or(lines.len(), |next| at + 1 + next);
    lines[at..end].join("\n")
}

/// True when `text` holds `place` not followed by another digit, so "src/lib.rs:5" is not found inside ":50".
fn names_place(text: &str, place: &str) -> bool {
    text.match_indices(place).any(|(at, _)| !text[at + place.len()..].starts_with(|ch: char| ch.is_ascii_digit()))
}
