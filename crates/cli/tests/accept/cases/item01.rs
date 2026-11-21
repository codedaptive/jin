//! Item 1: a declared check runs and leaves a receipt file under validation/tensile/ with its verdict, its failing
//! tests and the hash of its log; the log is in the store.
use std::fs;
use std::path::Path;

use crate::support::{new_repo, receipt_files, receipt_id, run_case, snapshot, tn, Checks, Json};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

/// One test that passes and one that fails with a message the case looks for in the store.
const LIB: &str = r#"pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn t_pass() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn t_fail() {
        panic!("ACCEPT-ONE-MSG");
    }
}
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_01_a_run_leaves_a_receipt_and_its_log() {
    run_case(1, |w, c| {
        let repo = new_repo(w, "one", &[("tensile.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = tn(w, &repo, &["run"]);
        c.check(ran.code == Some(1), &format!("tn run exits 1 (a test failed), saw {}", ran.shown()));

        let store = snapshot(&repo.join(".tensile"));
        let logs: Vec<&[u8]> =
            store.values().map(Vec::as_slice).filter(|bytes| contains(bytes, b"ACCEPT-ONE-MSG")).collect();

        let files = receipt_files(&repo, "demo");
        let names: Vec<String> = files.iter().map(|f| receipt_id(f)).collect();
        c.check(
            files.len() == 1 && is_hex(&names[0], 16, 16),
            &format!("one receipt validation/tensile/demo/<16 hex>.json, saw {names:?}"),
        );
        if let [file] = files.as_slice() {
            receipt_checks(c, file, &logs);
            only_receipt_and_lists(c, &repo, file);
        }

        let want = "a file under .tensile/ holds ACCEPT-ONE-MSG (the log)";
        c.check(!logs.is_empty(), &format!("{want}, saw {} files there", store.len()));
    });
}

/// The receipt's text: it parses, its outcome is failed, it names t_fail, and its log is a hash and one length, the
/// character count of a stored log (`logs`: the store files holding ACCEPT-ONE-MSG).
fn receipt_checks(c: &mut Checks, file: &Path, logs: &[&[u8]]) {
    let text = fs::read_to_string(file).unwrap_or_default();
    let json = match Json::parse(&text) {
        Ok(json) => json,
        Err(e) => return c.check(false, &format!("the receipt parses as JSON, saw {e}")),
    };
    c.check(true, "the receipt parses as JSON");
    let outcome = json.get("outcome").map(Json::strings).unwrap_or_default();
    c.check(outcome.contains(&"failed"), &format!("outcome failed, saw outcome {outcome:?}"));
    let tests = json.get("tests").map(Json::strings).unwrap_or_default();
    c.check(
        tests.iter().any(|s| s.contains("t_fail")),
        &format!("tests names the failing test t_fail, saw {:?}", tests.iter().take(8).collect::<Vec<_>>()),
    );
    let log = json.get("log");
    let object = log.is_some_and(|l| matches!(l, Json::Obj(_)));
    let hashed = log.is_some_and(|l| l.strings().iter().any(|s| is_hex(s, 16, usize::MAX)));
    let lengths = log.map(Json::numbers).unwrap_or_default();
    c.check(
        object && hashed && lengths.len() == 1,
        &format!("log is an object with a hex hash and one length, saw {log:?}"),
    );
    log_length_check(c, &lengths, logs);
}

/// The receipt's one log length equals the length in characters (Unicode scalar values) of a store file holding
/// ACCEPT-ONE-MSG. Any such file may be the log: the store can hold the message in other files too (its index).
fn log_length_check(c: &mut Checks, lengths: &[f64], logs: &[&[u8]]) {
    let want = "the receipt's log length is the character count of a store file holding ACCEPT-ONE-MSG";
    let counts: Vec<usize> =
        logs.iter().filter_map(|bytes| std::str::from_utf8(bytes).ok()).map(|text| text.chars().count()).collect();
    match lengths {
        [length] => c.check(
            counts.iter().any(|&chars| *length == chars as f64),
            &format!("{want}: receipt {length}, store files {counts:?}"),
        ),
        _ => c.check(false, &format!("{want}: receipt lengths {lengths:?}, store files {counts:?}")),
    }
}

/// The check's folder holds the receipt and lists of test names (tests-<hash>.txt), nothing else.
fn only_receipt_and_lists(c: &mut Checks, repo: &Path, file: &Path) {
    let receipt = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let others: Vec<String> = fs::read_dir(repo.join("validation/tensile/demo"))
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| *name != receipt && !(name.starts_with("tests-") && name.ends_with(".txt")))
                .collect()
        })
        .unwrap_or_default();
    let want = "validation/tensile/demo holds only the receipt and tests-*.txt";
    c.check(others.is_empty(), &format!("{want}, saw also {others:?}"));
}

fn is_hex(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}
