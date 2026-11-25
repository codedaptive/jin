//! Item 16: `ccjin status` exits 6 where a covered file changed since the receipt and names the file; `ccjin checks`
//! reports a bad check file with its place and the fix, exit 2, and refuses a receipt file whose name does not match
//! its text.
use std::fs;
use std::path::Path;

use crate::support::{ccjin, new_repo, receipt_files, receipt_id, run_case, write_file, Checks, Ran, World};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

/// A check with no `run`, which the spec makes required.
const BAD_CHECK_FILE: &str = "[[check]]\nid = \"demo\"\n";

const LIB: &str = "pub fn one() -> u32 {\n    1\n}\n\n#[test]\nfn t_one() {\n    assert_eq!(one(), 1);\n}\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_16_status_names_the_change_and_checks_finds_bad_files() {
    run_case(16, |w, c| {
        let repo = new_repo(w, "sixteen", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("ccjin run exits 0 (proven), saw {}", ran.shown()));

        write_file(&repo, "src/lib.rs", &format!("{LIB}\n// edited after the receipt\n"));
        let status = ccjin(w, &repo, &["status"]);
        c.check(
            status.code == Some(6) && status.stdout.contains("src/lib.rs"),
            &format!("ccjin status exits 6 and names src/lib.rs, saw {}", status.shown()),
        );

        bad_check_file(w, c, &repo);
        write_file(&repo, "jin.toml", CHECK_FILE);
        tampered_receipt(w, c, &repo);
    });
}

/// A check with no command: exit 2 and a problem line `jin.toml:<line>:<col>  what  fix`.
fn bad_check_file(w: &World, c: &mut Checks, repo: &Path) {
    write_file(repo, "jin.toml", BAD_CHECK_FILE);
    let ran = ccjin(w, repo, &["checks"]);
    c.check(ran.code == Some(2), &format!("ccjin checks on a check with no run exits 2, saw {}", ran.shown()));
    let line = problem_line(&ran);
    c.check(line.is_some(), &format!("a line names jin.toml:<line>:<col>, saw {}", ran.shown()));
    if let Some(line) = line {
        let fields = fields_after_place(line);
        c.check(fields >= 2, &format!("the problem line has a what and a fix after the place, saw {line:?}"));
    }
}

/// The receipt's text changed under its name: `ccjin checks` exits 2 and names the file.
fn tampered_receipt(w: &World, c: &mut Checks, repo: &Path) {
    let clean = ccjin(w, repo, &["checks"]);
    c.check(clean.code == Some(0), &format!("ccjin checks on the restored file exits 0, saw {}", clean.shown()));
    let files = receipt_files(repo, "demo");
    let [file] = files.as_slice() else {
        return c.check(false, &format!("one receipt in validation/jin/demo to change, saw {files:?}"));
    };
    let text = fs::read_to_string(file).unwrap_or_default();
    let changed = text.replacen("\"proven\"", "\"failed\"", 1);
    if changed == text {
        return c.check(false, "the receipt's text holds \"proven\" to change, saw none");
    }
    fs::write(file, changed).unwrap_or_else(|e| panic!("write {}: {e}", file.display()));
    let ran = ccjin(w, repo, &["checks"]);
    let id = receipt_id(file);
    let named = ran.stdout.contains(&id) || ran.stderr.contains(&id);
    c.check(
        ran.code == Some(2) && named,
        &format!("ccjin checks on a changed receipt exits 2 and names {id}, saw {}", ran.shown()),
    );
}

/// The first line of either stream that holds `jin.toml:<digits>:<digits>`.
fn problem_line(ran: &Ran) -> Option<&str> {
    ran.stdout.lines().chain(ran.stderr.lines()).find(|line| has_place(line))
}

fn has_place(text: &str) -> bool {
    text.match_indices("jin.toml:").any(|(at, key)| {
        let rest = &text[at + key.len()..];
        let (line, rest) = digits(rest);
        let Some(rest) = rest.strip_prefix(':').filter(|_| line > 0) else { return false };
        digits(rest).0 > 0
    })
}

/// How many leading ASCII digits `text` has, and the text after them.
fn digits(text: &str) -> (usize, &str) {
    let n = text.bytes().take_while(u8::is_ascii_digit).count();
    (n, &text[n..])
}

/// The non-empty fields after the one holding the place, the line split on runs of two or more spaces.
fn fields_after_place(line: &str) -> usize {
    let fields: Vec<&str> = line.split("  ").map(str::trim).filter(|f| !f.is_empty()).collect();
    fields.iter().position(|f| has_place(f)).map_or(0, |at| fields.len() - at - 1)
}
