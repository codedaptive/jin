//! Item 14: in a session, the saving in `--json` equals a hand count and the line matches it; the same receipt in the
//! same session counts once (docs/spec/SPEC-jin.md s16, SPEC-savings).
use std::fs;
use std::path::Path;

use crate::support::{
    ccjin_in_session, new_repo, receipt_files, run_case, tokens, without_member, Checks, Json, SavingsLine,
};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

const LIB: &str = "#[test]\nfn t_pass() {\n    assert_eq!(1 + 1, 2);\n}\n";

/// The members of `saved` the case reads: Tao's names with "engine" dropped (`runs` for `engine_runs`).
const KEYS: [&str; 7] =
    ["runs", "baseline_chars", "output_chars", "baseline_tokens", "output_tokens", "tokens_saved", "percent"];

#[test]
#[ignore = "acceptance: make accept"]
fn item_14_the_saving_equals_a_hand_count() {
    run_case(14, |w, c| {
        let repo = new_repo(w, "fourteen", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = ccjin_in_session(w, &repo, &["run", "--json", "demo"], "item-14-json");
        c.check(ran.code == Some(0), &format!("ccjin run --json demo exits 0, saw {}", ran.shown()));
        let log_chars = log_chars(c, &repo);
        let printed = ran.stdout.trim();
        // X counts the JSON object without `saved`, as ccjin writes it, its closing newline included: cut `saved` from
        // the untrimmed stdout.
        let rest = without_member(&ran.stdout, "saved");
        c.check(rest.is_some(), &format!("stdout is one JSON object with a saved member, saw {}", ran.shown()));
        if let (Some(log_chars), Some(rest)) = (log_chars, rest) {
            let out_chars = rest.chars().count();
            let (b, x) = (tokens(log_chars), tokens(out_chars));
            let (n, p) = saving(b, x);
            json_checks(c, printed, &[1, log_chars as u64, out_chars as u64, b, x, n, p]);
        }

        // Answered from the receipt, in a session that has not counted it: K is 1 and B is that receipt's log, as in
        // the JSON run.
        let ran = ccjin_in_session(w, &repo, &["run", "demo"], "item-14-text");
        let (first, after) = ran.stdout.split_once('\n').unwrap_or((&ran.stdout, ""));
        let line = SavingsLine::parse(first);
        let x = tokens(after.chars().count());
        let want = log_chars.map(tokens).map(|b| {
            let (n, p) = saving(b, x);
            SavingsLine { n, p, x, k: 1, b }
        });
        let ok = match &want {
            Some(want) => line.as_ref() == Some(want),
            None => line.as_ref().is_some_and(|l| l.k == 1),
        };
        let want = want.map_or("K 1".to_string(), |want| format!("{want:?}"));
        c.check(ok, &format!("the answered run's first line is the savings line with {want}, saw {line:?} from {first:?}"));

        // The same receipt again in the same session counts nothing: no savings line.
        let ran = ccjin_in_session(w, &repo, &["run", "demo"], "item-14-text");
        let first = ran.stdout.lines().next().unwrap_or_default();
        c.check(
            SavingsLine::parse(first).is_none(),
            &format!("a receipt this session counted gives no savings line, saw {first:?} ({})", ran.shown()),
        );
    });
}

/// N = B - X, never below 0; P = N * 100 / B rounded down, 0 when B is 0 (SPEC-savings, "The numbers").
fn saving(b: u64, x: u64) -> (u64, u64) {
    let n = b.saturating_sub(x);
    (n, (n * 100).checked_div(b).unwrap_or(0))
}

/// The length of the run's log, from its one receipt's `log` object (the one number beside the hash).
fn log_chars(c: &mut Checks, repo: &Path) -> Option<usize> {
    let files = receipt_files(repo, "demo");
    let [file] = files.as_slice() else {
        c.check(false, &format!("one receipt in validation/jin/demo/, saw {files:?}"));
        return None;
    };
    let json = Json::parse(&fs::read_to_string(file).unwrap_or_default());
    let numbers = json.as_ref().ok().and_then(|j| j.get("log")).map(Json::numbers).unwrap_or_default();
    match numbers.as_slice() {
        [chars] => Some(*chars as usize),
        _ => {
            c.check(false, &format!("the receipt's log holds one number (its length), saw {numbers:?}"));
            None
        }
    }
}

/// Each member of `saved` named in KEYS equals its hand-counted value in `want`, in the same order.
fn json_checks(c: &mut Checks, printed: &str, want: &[u64; 7]) {
    let saved = Json::parse(printed).ok().and_then(|j| j.get("saved").cloned());
    let found: Vec<String> = match &saved {
        Some(Json::Obj(members)) => members.iter().map(|(k, _)| k.clone()).collect(),
        _ => return c.check(false, &format!("saved is an object, saw {saved:?}")),
    };
    for (key, want) in KEYS.iter().zip(want) {
        let got = saved.as_ref().and_then(|s| s.get(key)).and_then(Json::as_f64);
        c.check(
            got == Some(*want as f64),
            &format!("saved.{key} = {want} by hand count, saw {got:?} (saved holds {found:?})"),
        );
    }
}
