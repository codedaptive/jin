use std::fs;
use std::path::Path;
use std::process::Command;

use crate::support::{cmd_env, git, marks, new_repo, run_case, write_file, Checks, Json, Ran, World};

const ID: &str = "keyed";
const NAME: &str = "MODEL_DIR";
const ALPHA: &str = "model-alpha-item39";
const BRAVO: &str = "model-bravo-item39";
const ALPHA_HASH: &str = "9596cf9253a06672";
const STARTED: &str = "item39 started";

#[cfg(not(windows))]
const COMMAND: [&str; 3] = ["sh", "-c", "echo 'item39 started' >> \"$CCJIN_ACCEPT_MARK\""];

#[cfg(windows)]
const COMMAND: [&str; 4] = [
    "powershell",
    "-NoProfile",
    "-Command",
    "'item39 started' | Out-File -Append -Encoding ascii $env:CCJIN_ACCEPT_MARK; exit 0",
];

#[test]
#[ignore = "acceptance: make accept"]
fn item_39_caller_env_values_key_the_answer() {
    run_case(39, |w, c| {
        let repo = new_repo(w, "thirty-nine", &[("jin.toml", &check_file(w, "", "")), ("src/lib.rs", "")]);
        run_step(c, w, &repo, "not yet named, unset", None, true, &[]);
        write_file(&repo, "jin.toml", &check_file(w, "", &format!("caller_env = [\"{NAME}\"]\n")));
        git(w, &repo, &["commit", "-q", "-a", "-m", "name the variable"]);
        run_step(c, w, &repo, "named the first time", None, true, &[NAME]);
        run_step(c, w, &repo, "unset again", None, false, &[]);
        status_proven(c, w, &repo, None);
        let set = run_step(c, w, &repo, "unset to set", Some(ALPHA), true, &[NAME]);
        receipt_holds(c, &repo, set.as_ref(), &Json::Str(ALPHA_HASH.into()));
        run_step(c, w, &repo, "the same value", Some(ALPHA), false, &[]);
        status_proven(c, w, &repo, Some(ALPHA));
        run_step(c, w, &repo, "value changed", Some(BRAVO), true, &[NAME]);
        let unset = run_step(c, w, &repo, "set to unset", None, true, &[NAME]);
        receipt_holds(c, &repo, unset.as_ref(), &Json::Null);
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "-m", "receipts"]);
        for value in [None, Some(ALPHA), Some(BRAVO)] {
            let proven = call(c, w, &repo, &["proven", "HEAD"], value);
            c.check(proven.code == Some(0), &format!("ccjin proven HEAD with {NAME}={value:?}: exit 0, saw {}", proven.shown()));
        }
        checks_refuse(c, w, &repo);
    });
}

fn check_file(w: &World, more_env: &str, extra: &str) -> String {
    let mark = w.marks.display().to_string();
    format!(
        "[[check]]\nid = \"{ID}\"\nkind = \"command\"\nrun = {COMMAND:?}\ncovers = [\"src\"]\n\
         env = {{ CCJIN_ACCEPT_MARK = {mark:?}{more_env} }}\n{extra}"
    )
}

fn call(c: &mut Checks, w: &World, repo: &Path, args: &[&str], value: Option<&str>) -> Ran {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ccjin"));
    cmd.args(args).current_dir(repo);
    cmd_env(w, &mut cmd);
    if let Some(value) = value {
        cmd.env(NAME, value);
    }
    let out = cmd.output().unwrap_or_else(|e| panic!("start ccjin {}: {e}", args.join(" ")));
    let ran = Ran {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    };
    let both = format!("{}{}", ran.stdout, ran.stderr);
    let leaked = [ALPHA, BRAVO].iter().any(|v| both.contains(v));
    c.check(!leaked, &format!("ccjin {} never prints a value of {NAME}, saw {}", args.join(" "), ran.shown()));
    ran
}

fn first_check(ran: &Ran) -> Option<Json> {
    match Json::parse(&ran.stdout).ok()?.get("checks")? {
        Json::Arr(checks) => checks.first().cloned(),
        _ => None,
    }
}

fn run_step(
    c: &mut Checks,
    w: &World,
    repo: &Path,
    label: &str,
    value: Option<&str>,
    starts: bool,
    differs: &[&str],
) -> Option<Json> {
    let before = marks(w).matches(STARTED).count();
    let ran = call(c, w, repo, &["run", "--json"], value);
    let started = marks(w).matches(STARTED).count() - before;
    let check = first_check(&ran);
    let answered = check.as_ref().and_then(|j| j.get("answered"));
    let names = check.as_ref().and_then(|j| j.get("caller_env"));
    let want_names = Json::Arr(differs.iter().map(|n| Json::Str(n.to_string())).collect());
    let ok = ran.code == Some(0)
        && started == usize::from(starts)
        && answered == Some(&Json::Bool(!starts))
        && names == Some(&want_names);
    let want = format!("ccjin run, {label}: exit 0, started {}, answered {}, caller_env {differs:?}", usize::from(starts), !starts);
    c.check(ok, &format!("{want}, saw started {started}, {}", ran.shown()));
    check
}

fn status_proven(c: &mut Checks, w: &World, repo: &Path, value: Option<&str>) {
    let ran = call(c, w, repo, &["status", "--json"], value);
    let verdict = first_check(&ran).and_then(|j| j.get("verdict").and_then(Json::as_str).map(String::from));
    let ok = ran.code == Some(0) && verdict.as_deref() == Some("proven");
    c.check(ok, &format!("ccjin status with {NAME}={value:?}: exit 0, proven, saw {}", ran.shown()));
}

fn receipt_holds(c: &mut Checks, repo: &Path, check: Option<&Json>, want: &Json) {
    let id = check.and_then(|j| j.get("receipt")).and_then(Json::as_str).unwrap_or_default();
    let text = fs::read_to_string(repo.join(format!("validation/jin/{ID}/{id}.json"))).unwrap_or_default();
    let held = Json::parse(&text).ok().and_then(|r| r.get("code")?.get("caller_env")?.get(NAME).cloned());
    let ok = held.as_ref() == Some(want) && !text.contains(ALPHA) && !text.contains(BRAVO);
    c.check(ok, &format!("receipt {id} holds code.caller_env.{NAME} = {want:?} and no value, saw {held:?}"));
}

fn checks_refuse(c: &mut Checks, w: &World, repo: &Path) {
    let also_in_env = (NAME, check_file(w, &format!(", {NAME} = \"x\""), &format!("caller_env = [\"{NAME}\"]\n")));
    let homes = ["HOME", "home", "TMPDIR", "TmpDir", "USERPROFILE", "userprofile"]
        .map(|name| (name, check_file(w, "", &format!("caller_env = [\"{name}\"]\n"))));
    for (name, text) in std::iter::once(also_in_env).chain(homes) {
        write_file(repo, "jin.toml", &text);
        let ran = call(c, w, repo, &["checks", "--json"], None);
        let named = match Json::parse(&ran.stdout).ok().and_then(|r| r.get("problems").cloned()) {
            Some(Json::Arr(problems)) => problems.iter().any(|p| names_with_fix(p, name)),
            _ => false,
        };
        let want = format!("ccjin checks with {name} in caller_env: exit 2, a problem naming it with its fix");
        c.check(ran.code == Some(2) && named, &format!("{want}, saw {}", ran.shown()));
    }
}

fn names_with_fix(problem: &Json, name: &str) -> bool {
    let fix = problem.get("fix").and_then(Json::as_str).is_some_and(|f| !f.is_empty());
    fix && problem.strings().iter().any(|s| s.contains(name))
}
