//! Item 22: a shared receipt holds no path outside the repository, no host name and no log, and a token in a failing
//! message is taken out.
use std::fs;
use std::process::Command;

use crate::support::{ccjin, new_repo, receipt_files, run_case, snapshot};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

/// A made-up token in a GitHub token's shape, `ghp_` and 36 letters and digits, which the receipt's scrub removes.
const TOKEN: &str = "ghp_FAKE00000000000000000000000000000000";

/// The failing test's message: a marker the receipt keeps, then the token (TOKEN is replaced by it) it must not.
const LIB: &str = r#"pub fn one() -> u32 {
    1
}

#[test]
fn t_token_leak() {
    panic!("ACCEPT-TWENTYTWO login with TOKEN");
}
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_22_a_shared_receipt_is_scrubbed() {
    run_case(22, |w, c| {
        let lib = LIB.replace("TOKEN", TOKEN);
        let repo = new_repo(w, "twentytwo", &[("jin.toml", CHECK_FILE), ("src/lib.rs", &lib)]);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(1), &format!("ccjin run exits 1 (a test failed), saw {}", ran.shown()));

        let files = receipt_files(&repo, "demo");
        let [file] = files.as_slice() else {
            return c.check(false, &format!("one receipt in validation/jin/demo, saw {files:?}"));
        };
        let receipt = fs::read_to_string(file).unwrap_or_default();
        c.check(receipt.contains("t_token_leak"), "the receipt names the failing test t_token_leak");
        c.check(receipt.contains("ACCEPT-TWENTYTWO"), "the receipt keeps the failing message's text before the token");

        let canonical = fs::canonicalize(&repo).unwrap_or_else(|_| repo.clone());
        let mut banned = vec![
            ("the token", TOKEN.to_string()),
            ("the repository's path", repo.to_string_lossy().into_owned()),
            ("the repository's canonical path", canonical.to_string_lossy().into_owned()),
            ("the home folder", w.home.to_string_lossy().into_owned()),
            ("the log's \"Compiling\"", "Compiling".to_string()),
            ("the log's \"test result:\"", "test result:".to_string()),
        ];
        banned.extend(host_names().into_iter().map(|name| ("the host name", name)));
        // Every shared file: the receipt and the lists of test names beside it.
        let shared = snapshot(&repo.join("validation/jin"));
        for (what, value) in &banned {
            let holders: Vec<&String> = shared
                .iter()
                .filter(|(_, bytes)| String::from_utf8_lossy(bytes).contains(value.as_str()))
                .map(|(rel, _)| rel)
                .collect();
            let want = format!("no file under validation/jin/ holds {what} ({value})");
            c.check(holders.is_empty(), &format!("{want}, saw it in {holders:?}"));
        }
    });
}

/// The machine's host name, and its first label when that differs; only names of three or more characters, so a
/// short one does not match by chance.
fn host_names() -> Vec<String> {
    let full = Command::new("hostname")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default();
    let short = full.split('.').next().unwrap_or_default().to_string();
    let mut names = vec![full];
    if names[0] != short {
        names.push(short);
    }
    names.retain(|name| name.chars().count() >= 3);
    names
}
