use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::support::{
    ccjin, cmd_env, git, marks, new_repo, only_receipt_id, real_tool, run_case, snapshot, write_file, Checks, Json,
    Ran, World,
};

#[cfg(not(windows))]
const COMMAND: [&str; 3] = [
    "sh",
    "-c",
    "t=\"$CCJIN_RUN_TOKEN\"; [ -n \"$t\" ] && [ -f \"$t\" ] || exit 1; first=; \
     IFS= read -r first < \"$t\" || [ -n \"$first\" ] || exit 1; \
     [ \"$first\" = \"ccjin run token 1\" ] || exit 1; echo \"token $t\" >> \"$CCJIN_ACCEPT_MARK\"",
];

#[cfg(windows)]
const COMMAND: [&str; 4] = [
    "powershell",
    "-NoProfile",
    "-Command",
    "$t = $env:CCJIN_RUN_TOKEN; if (-not $t -or -not (Test-Path -LiteralPath $t -PathType Leaf)) { exit 1 }; \
     if ((Get-Content -LiteralPath $t -TotalCount 1) -ne 'ccjin run token 1') { exit 1 }; \
     \"token $t\" | Out-File -Append -Encoding ascii $env:CCJIN_ACCEPT_MARK; exit 0",
];

const TOKEN_LINE: &str = "token ";
const TOKEN_NAME: &str = "run-token-";

const CONFTEST: &str = r#"import os

import pytest

CCJIN_REQUIRED = False


def ccjin_started_this_run():
    path = os.environ.get("CCJIN_RUN_TOKEN", "")
    if not path:
        return False
    try:
        with open(path, encoding="utf-8") as token:
            return token.readline().rstrip("\r\n") == "ccjin run token 1"
    except (OSError, UnicodeDecodeError):
        return False


def pytest_configure(config):
    if not (CCJIN_REQUIRED or os.environ.get("CODETEAM_SESSION")):
        return
    if not ccjin_started_this_run():
        raise pytest.UsageError("run this through ccjin run")
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_40_only_a_ccjin_started_run_carries_a_run_token() {
    run_case(40, |w, c| {
        let repo = new_repo(w, "forty", &[("jin.toml", &check_file(&mark_env(w, ""))), ("src/lib.rs", "")]);
        let used = verbs_prove(c, w, &repo);
        let left: Vec<String> = snapshot(&repo).into_keys().filter(|k| k.contains(TOKEN_NAME)).collect();
        c.check(left.is_empty(), &format!("no {TOKEN_NAME} file is left in the repository or its store, saw {left:?}"));
        started_by_hand(c, w, &repo, used.first());
        checks_refuse(c, w, &repo);
        pytest_by_hand(c, w);
    });
}

fn mark_env(w: &World, more: &str) -> String {
    format!("env = {{ CCJIN_ACCEPT_MARK = {:?}{more} }}\n", w.marks.display().to_string())
}

fn check_file(extra: &str) -> String {
    format!("[[check]]\nid = \"token\"\nkind = \"command\"\nrun = {COMMAND:?}\n{extra}")
}

fn verbs_prove(c: &mut Checks, w: &World, repo: &Path) -> Vec<String> {
    let mut used = proven(c, w, repo, &["run", "--json"], first_verdict);
    let id = only_receipt_id(repo, "token");
    git(w, repo, &["add", "-A"]);
    git(w, repo, &["commit", "-q", "-m", "receipt"]);
    used.extend(proven(c, w, repo, &["reproduce", &id, "--json"], check_verdict));
    used.extend(proven(c, w, repo, &["learn", "--json"], first_verdict));
    used
}

fn proven(c: &mut Checks, w: &World, repo: &Path, args: &[&str], verdict: fn(&Json) -> Option<&str>) -> Vec<String> {
    let label = format!("ccjin {}", args.join(" "));
    let before = marks(w).len();
    let ran = ccjin(w, repo, args);
    let report = Json::parse(&ran.stdout).ok();
    let seen = report.as_ref().and_then(verdict);
    c.check(seen == Some("proven"), &format!("{label}: the check is proven, saw {seen:?}, {}", ran.shown()));
    let after = marks(w);
    let tokens: Vec<String> = after
        .get(before..)
        .unwrap_or("")
        .lines()
        .filter_map(|l| l.strip_prefix(TOKEN_LINE))
        .map(String::from)
        .collect();
    c.check(!tokens.is_empty(), &format!("{label}: the command read a run token, saw {}", ran.shown()));
    for token in &tokens {
        token_gone(c, &label, Path::new(token));
    }
    tokens
}

fn first_verdict(report: &Json) -> Option<&str> {
    match report.get("checks")? {
        Json::Arr(checks) => checks.first()?.get("verdict")?.as_str(),
        _ => None,
    }
}

fn check_verdict(report: &Json) -> Option<&str> {
    report.get("check")?.get("verdict")?.as_str()
}

fn token_gone(c: &mut Checks, label: &str, token: &Path) {
    let left: Vec<String> = token
        .parent()
        .and_then(|dir| fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(TOKEN_NAME))
        .collect();
    let gone = !token.exists() && left.is_empty();
    let want = format!("{label}: {} is removed and its folder holds no {TOKEN_NAME} file", token.display());
    c.check(gone, &format!("{want}, saw exists {}, left {left:?}", token.exists()));
}

fn started_by_hand(c: &mut Checks, w: &World, repo: &Path, used: Option<&String>) {
    let unset = by_hand(w, repo, COMMAND[0], &COMMAND[1..], &[]);
    c.check(unset.code != Some(0), &format!("the command by hand, CCJIN_RUN_TOKEN unset, fails, saw {}", unset.shown()));
    let Some(token) = used else {
        return c.check(false, "the command by hand with an earlier run's token: no earlier token to name");
    };
    let stale = by_hand(w, repo, COMMAND[0], &COMMAND[1..], &[("CCJIN_RUN_TOKEN", token)]);
    let want = format!("the command by hand, CCJIN_RUN_TOKEN={token}, fails");
    c.check(stale.code != Some(0), &format!("{want}, saw {}", stale.shown()));
}

fn checks_refuse(c: &mut Checks, w: &World, repo: &Path) {
    let cases = [
        ("env", mark_env(w, ", CCJIN_RUN_TOKEN = \"x\"")),
        ("caller_env", format!("{}caller_env = [\"CCJIN_RUN_TOKEN\"]\n", mark_env(w, ""))),
    ];
    for (key, extra) in cases {
        write_file(repo, "jin.toml", &check_file(&extra));
        let ran = ccjin(w, repo, &["checks", "--json"]);
        let report = Json::parse(&ran.stdout).ok();
        let named = match report.as_ref().and_then(|r| r.get("problems")) {
            Some(Json::Arr(problems)) => problems.iter().any(names_token_with_fix),
            _ => false,
        };
        let want = format!("ccjin checks with CCJIN_RUN_TOKEN in {key}: exit 2, a problem naming it with its fix");
        c.check(ran.code == Some(2) && named, &format!("{want}, saw {}", ran.shown()));
    }
}

fn names_token_with_fix(problem: &Json) -> bool {
    let fix = problem.get("fix").and_then(Json::as_str).is_some_and(|f| !f.is_empty());
    fix && problem.strings().iter().any(|s| s.contains("CCJIN_RUN_TOKEN"))
}

fn pytest_by_hand(c: &mut Checks, w: &World) {
    let path = env::var_os("PATH").unwrap_or_default();
    let mut python = None;
    for tool in ["python3", "pytest"] {
        let Some(found) = real_tool(tool, &path) else {
            return c.check(false, &format!("pytest by hand: not run, {tool} is not on this machine"));
        };
        python = python.or(Some(found));
    }
    let Some(python) = python else { return };
    let files = [
        ("src/lib.rs", ""),
        (".gitignore", "target/\nout/\n__pycache__/\n.pytest_cache/\n"),
        ("conftest.py", CONFTEST),
        ("test_ok.py", "def test_ok():\n    assert True\n"),
    ];
    let repo = new_repo(w, "forty-python", &files);
    let args = ["-m", "pytest", "-p", "no:cacheprovider"];
    let quiet = ("PYTHONDONTWRITEBYTECODE", "1");
    let session = by_hand(w, &repo, &python, &args, &[quiet, ("CODETEAM_SESSION", "forty")]);
    let stopped = session.code != Some(0)
        && format!("{}{}", session.stdout, session.stderr).contains("run this through ccjin run");
    let want = "pytest by hand with CODETEAM_SESSION set stops with \"run this through ccjin run\"";
    c.check(stopped, &format!("{want}, saw {}", session.shown()));
    let plain = by_hand(w, &repo, &python, &args, &[quiet]);
    let want = "pytest by hand with neither CODETEAM_SESSION nor CCJIN_REQUIRED runs: exit 0";
    c.check(plain.code == Some(0), &format!("{want}, saw {}", plain.shown()));
}

fn by_hand(w: &World, dir: &Path, program: impl AsRef<OsStr>, args: &[&str], vars: &[(&str, &str)]) -> Ran {
    let mut cmd = Command::new(program.as_ref());
    cmd.args(args).current_dir(dir);
    cmd_env(w, &mut cmd);
    cmd.envs(vars.iter().copied());
    let out = cmd.output().unwrap_or_else(|e| panic!("start {}: {e}", program.as_ref().to_string_lossy()));
    Ran {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}
