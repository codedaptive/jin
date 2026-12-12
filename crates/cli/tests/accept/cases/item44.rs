use crate::support::{ccjin, new_repo, run_case, Json};

#[test]
#[ignore = "acceptance: make accept"]
fn item_44_failure_tail_and_help() {
    run_case(44, |w, c| {
        let check = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"sh\", \"output.sh\"]\n";
        let script = "i=1\nwhile [ $i -le 27 ]; do echo line-$i; i=$((i+1)); done\nprintf 'error-28\\nerror-29\\nerror-30\\n'\nexit 1\n";
        let repo = new_repo(w, "forty-four-command", &[("jin.toml", check), ("output.sh", script), ("src/lib.rs", "")]);
        let expected = ["line-11", "line-12", "line-13", "line-14", "line-15", "line-16", "line-17", "line-18", "line-19", "line-20", "line-21", "line-22", "line-23", "line-24", "line-25", "line-26", "line-27", "error-28", "error-29", "error-30"];
        let plain = ccjin(w, &repo, &["run"]);
        let tail = format!("  last 20 lines of its output:\n{}", expected.iter().map(|s| format!("    {s}\n")).collect::<String>());
        c.check(plain.code == Some(1) && plain.stdout.contains("failed") && plain.stdout.contains("not counted") && plain.stdout.contains(&tail), &format!("failed uncounted command shows its last 20 lines: {}", plain.shown()));
        let json = ccjin(w, &repo, &["run", "--json"]);
        let parsed = Json::parse(&json.stdout).ok();
        let entry = match parsed.as_ref().and_then(|v| v.get("checks")) { Some(Json::Arr(checks)) => checks.first(), _ => None };
        let wanted = Json::Arr(expected.iter().map(|s| Json::Str((*s).into())).collect());
        c.check(json.code == Some(1) && entry.and_then(|v| v.get("verdict")).and_then(Json::as_str) == Some("failed") && entry.and_then(|v| v.get("tests")).and_then(|v| v.get("not_counted")) == Some(&Json::Bool(true)) && entry.and_then(|v| v.get("log_tail")) == Some(&wanted), &format!("JSON gives failed, not counted and the same tail: {}", json.shown()));

        let check = "[[check]]\nid = \"demo\"\nkind = \"test\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\n";
        let repo = new_repo(w, "forty-four-test", &[("jin.toml", check), ("src/lib.rs", "#[test] fn failing_case() { panic!(\"failure\"); }\n")]);
        let plain = ccjin(w, &repo, &["run"]);
        c.check(plain.code == Some(1) && plain.stdout.contains("failing_case") && !plain.stdout.contains("  last "), &format!("failing test is named with no tail: {}", plain.shown()));
        let json = ccjin(w, &repo, &["run", "--json"]);
        let parsed = Json::parse(&json.stdout).ok();
        let entry = match parsed.as_ref().and_then(|v| v.get("checks")) { Some(Json::Arr(checks)) => checks.first(), _ => None };
        c.check(json.code == Some(1) && entry.is_some_and(|v| v.get("log_tail").is_none() && v.get("failures").is_some_and(|f| f.strings().iter().any(|s| s.contains("failing_case")))), &format!("JSON names failing test without log_tail: {}", json.shown()));

        let reference = ccjin(w, &repo, &["help"]);
        c.check(reference.code == Some(0) && reference.stdout.lines().any(|line| line == "usage:"), &format!("help prints the reference: {}", reference.shown()));
        for args in [["init", "--help"], ["status", "-h"], ["run", "--help"]] {
            let help = ccjin(w, &repo, &args);
            c.check(help.code == Some(0) && help.stdout == reference.stdout, &format!("{} prints the reference: {}", args.join(" "), help.shown()));
        }
        let adhoc = new_repo(w, "forty-four-adhoc", &[("src/lib.rs", "")]);
        let live = ccjin(w, &adhoc, &["run", "--fresh", "--live", "--", "sh", "-c", "echo $1", "x", "--help"]);
        c.check(live.code == Some(0) && live.stderr.lines().any(|line| line == "--help"), &format!("the command prints --help: {}", live.shown()));
    });
}
