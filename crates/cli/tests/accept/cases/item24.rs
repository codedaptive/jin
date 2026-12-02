//! Item 24: a `fresh` check is unproven without `--max-age`.
use crate::support::{ccjin, git, new_repo, run_case};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\nfresh = true\n";

const LIB: &str = "pub fn one() -> u32 {\n    1\n}\n\n#[test]\nfn t_one() {\n    assert_eq!(one(), 1);\n}\n";

/// The age `--max-age` is given. s6 and s12 name `--max-age <time>` and leave the form of the time open; this case
/// writes it as a number and a unit, `1h`, far longer than the case takes.
const MAX_AGE: &str = "1h";

#[test]
#[ignore = "acceptance: make accept"]
fn item_24_a_fresh_check_is_unproven_without_max_age() {
    run_case(24, |w, c| {
        let repo = new_repo(w, "twentyfour", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("ccjin run exits 0 (proven), saw {}", ran.shown()));
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "receipts"]);

        // With --max-age first: these are the proven answers the unproven ones below are told apart from.
        for args in [&["status", "--max-age", MAX_AGE][..], &["proven", "HEAD", "--max-age", MAX_AGE]] {
            let ran = ccjin(w, &repo, args);
            let verb = format!("ccjin {}", args.join(" "));
            let want = format!("{verb} counts the young receipt: exit 0 (proven)");
            c.check(ran.code == Some(0), &format!("{want}, saw {}", ran.shown()));
            if ran.code == Some(2) {
                return;
            }
        }
        for args in [&["status"][..], &["proven", "HEAD"]] {
            let ran = ccjin(w, &repo, args);
            let verb = format!("ccjin {}", args.join(" "));
            let unproven = ran.code == Some(6) && ran.stdout.contains("unproven");
            c.check(unproven, &format!("{verb} without --max-age: exit 6 and \"unproven\", saw {}", ran.shown()));
        }
    });
}
