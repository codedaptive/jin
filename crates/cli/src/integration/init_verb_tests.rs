use std::fs;

use serde_json::{json, Value};

use super::scratch_repo::{Scratch, CHECK};

const ATTR: &str = "validation/jin/** -diff merge=binary";
const WHY: &str = "no Cargo.toml and no pytest configuration (pyproject.toml [tool.pytest.ini_options], pytest.ini, setup.cfg [tool:pytest], tox.ini [pytest] or conftest.py) at the top of the repository";
const ADD_ALL: &str = "git add jin.toml validation/jin .gitattributes, then: ccjin checks";
const ADD_EXISTING: &str = "git add validation/jin .gitattributes, then: ccjin checks";

macro_rules! init_help_cases {
    ($( $name:ident: $flag:literal; )*) => { $(
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
            let (code, out, err) = repo.run(&["init", $flag]);
            assert_eq!(code, 0, "{out} {err}");
            assert_eq!(out, crate::verbs::help_text());
            assert!(err.is_empty(), "{err}");
            assert!(!repo.0.join("jin.toml").exists());
            assert!(!repo.0.join(".gitattributes").exists());
            assert!(!repo.0.join("validation").exists());
        }
    )* };
}

init_help_cases! {
    init_verb_help_long: "--help";
    init_verb_help_short: "-h";
}

fn init(repo: &Scratch, json_output: bool, text: &str, expected: Value) {
    let args: &[&str] = if json_output { &["init", "--no-learn", "--json"] } else { &["init", "--no-learn"] };
    let (code, out, err) = repo.run(args);
    assert_eq!(code, 0, "{out} {err}");
    if json_output {
        assert_eq!(serde_json::from_str::<Value>(&out).unwrap(), expected);
    } else {
        assert_eq!(out, text);
    }
}

fn shape_case(cargo: bool, json_output: bool) {
    let repo = Scratch::repo();
    let (shape, ids, tool) = if cargo {
        repo.write("Cargo.toml", "[workspace]\nmembers = [\"core\"]\n");
        repo.write("core/Cargo.toml", "[package]\nname = \"core\"\nversion = \"0.1.0\"\n");
        repo.write("core/src/lib.rs", "pub fn a() {}\n");
        repo.write("core/tests/t.rs", "#[test] fn t() {}\n");
        ("cargo workspace", vec!["core-unit", "core-integration"], "cargo")
    } else {
        repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
        repo.write("tests/test_a.py", "def test_a(): pass\n");
        ("pytest", vec!["pytest"], "pytest")
    };
    repo.commit("fixture");
    init(&repo, json_output, &format!(
        "wrote jin.toml ({shape}): {}\nmade validation/jin/\nadded {ATTR} to .gitattributes\nnext: {ADD_ALL}\n",
        ids.join(", ")
    ), json!({"verb":"init", "check_file":"written", "shapes":[shape], "checks":ids, "notes":[],
        "why":null, "folder":"made", "gitattributes":"added", "run_log_line":false, "changed":true, "exit":0, "next":ADD_ALL}));
    let paths = ["jin.toml", ".gitattributes", "validation/jin/.gitkeep"];
    let before: Vec<_> = paths.iter().map(|path| fs::read(repo.0.join(path)).unwrap()).collect();
    assert_eq!(before[1], b"validation/jin/** -diff merge=binary\n");
    assert_eq!(repo.git(&["add", "-A"]).code, Some(0));
    let (code, out, err) = repo.run(&["checks", "--json"]);
    // A missing program makes checks unavailable rather than invalid.
    assert_eq!(code, if procio::which(tool).is_some() { 0 } else { 3 }, "{out} {err}");
    let checks: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(checks["problems"], json!([]));
    let actual: Vec<_> = checks["checks"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(actual, ids);
    if cargo {
        let (code, out, err) = repo.run(&["status"]);
        assert_eq!(code, 6, "{out} {err}");
        assert!(!out.lines().any(|line| line.contains(".gitkeep")), "{out}");
    }
    let kept = "jin.toml is there already: not changed\nvalidation/jin/ is there already\n.gitattributes has validation/jin/** -diff merge=binary already\nnothing changed\nnext: ccjin checks\n";
    let kept_json = json!({"verb":"init", "check_file":"kept", "shapes":[], "checks":[], "notes":[], "why":null,
        "folder":"there", "gitattributes":"there", "run_log_line":false, "changed":false, "exit":0, "next":"ccjin checks"});
    init(&repo, false, kept, kept_json.clone());
    init(&repo, true, kept, kept_json);
    for (path, original) in paths.iter().zip(before) {
        assert_eq!(fs::read(repo.0.join(path)).unwrap(), original, "{path}");
    }
}

// Each row is a separate libtest case, including both representations of a new proposal.
macro_rules! shape_cases {
    ($( $name:ident: $cargo:expr, $json:expr; )*) => { $(
        #[test]
        fn $name() { shape_case($cargo, $json); }
    )* };
}
shape_cases! {
    init_verb_cargo_plain: true, false;
    init_verb_cargo_json: true, true;
    init_verb_pytest_plain: false, false;
    init_verb_pytest_json: false, true;
}

fn attributes_case(case: &str, json_output: bool) {
    let repo = Scratch::repo();
    repo.write("jin.toml", CHECK);
    repo.write("validation/jin/.gitkeep", "");
    let original = if case == "replace" {
        "before text\nvalidation/jin/** -diff\nafter text\n"
    } else {
        "before text\nafter text\n"
    };
    repo.write(".gitattributes", original);
    repo.commit("fixture");
    let expected = if case == "replace" {
        "before text\nvalidation/jin/** -diff merge=binary\nafter text\n"
    } else {
        "before text\nafter text\nvalidation/jin/** -diff merge=binary\n"
    };
    if case == "repeat" {
        let (code, out, err) = repo.run(&["init", "--no-learn"]);
        assert_eq!(code, 0, "{out} {err}");
        assert_eq!(fs::read_to_string(repo.0.join(".gitattributes")).unwrap(), expected);
        repo.commit("initialized");
    }
    let args: &[&str] = if json_output { &["init", "--no-learn", "--json"] } else { &["init", "--no-learn"] };
    let (code, out, err) = repo.run(args);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(fs::read_to_string(repo.0.join(".gitattributes")).unwrap(), expected, "{out}");
    if json_output {
        let report: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(report["gitattributes"], match case { "replace" => "replaced", "add" => "added", _ => "there" }, "{out}");
        if case == "repeat" { assert_eq!(report["changed"], false, "{out}"); }
    } else {
        let message = match case {
            "replace" => "replaced validation/jin/** -diff with validation/jin/** -diff merge=binary in .gitattributes",
            "add" => "added validation/jin/** -diff merge=binary to .gitattributes",
            _ => ".gitattributes has validation/jin/** -diff merge=binary already",
        };
        assert!(out.contains(message), "{out}");
        if case == "repeat" { assert!(out.contains("nothing changed"), "{out}"); }
    }
}

macro_rules! attributes_cases {
    ($( $name:ident: $case:literal, $json:expr; )*) => { $(
        #[test]
        fn $name() { attributes_case($case, $json); }
    )* };
}
attributes_cases! {
    init_attributes_replace_plain: "replace", false;
    init_attributes_replace_json: "replace", true;
    init_attributes_add_plain: "add", false;
    init_attributes_add_json: "add", true;
    init_attributes_repeat_plain: "repeat", false;
    init_attributes_repeat_json: "repeat", true;
}

fn no_shape_case(json_output: bool) {
    let repo = Scratch::repo();
    repo.write("README.txt", "nothing to detect\n");
    repo.commit("fixture");
    init(&repo, json_output, &format!(
        "wrote no jin.toml: {WHY}\nmade validation/jin/\nadded {ATTR} to .gitattributes\nnext: write jin.toml by hand\n"
    ), json!({"verb":"init", "check_file":"no shape", "shapes":[], "checks":[], "notes":[], "why":WHY,
        "folder":"made", "gitattributes":"added", "run_log_line":false, "changed":true, "exit":0, "next":"write jin.toml by hand"}));
    assert!(!repo.0.join("jin.toml").exists());
    assert!(repo.0.join("validation/jin/.gitkeep").is_file());
    assert_eq!(fs::read(repo.0.join(".gitattributes")).unwrap(), b"validation/jin/** -diff merge=binary\n");
}

fn existing_case(json_output: bool) {
    let repo = Scratch::repo();
    repo.write("jin.toml", CHECK);
    repo.write(".gitattributes", "*.png binary");
    repo.commit("fixture");
    init(&repo, json_output, &format!(
        "jin.toml is there already: not changed\nmade validation/jin/\nadded {ATTR} to .gitattributes\nnext: {ADD_EXISTING}\n"
    ), json!({"verb":"init", "check_file":"kept", "shapes":[], "checks":[], "notes":[], "why":null,
        "folder":"made", "gitattributes":"added", "run_log_line":false, "changed":true, "exit":0, "next":ADD_EXISTING}));
    assert_eq!(fs::read(repo.0.join("jin.toml")).unwrap(), CHECK.as_bytes());
    assert_eq!(fs::read(repo.0.join(".gitattributes")).unwrap(), b"*.png binary\nvalidation/jin/** -diff merge=binary\n");
    assert!(repo.0.join("validation/jin/.gitkeep").is_file());
}

macro_rules! other_cases {
    ($( $name:ident: $case:ident, $json:expr; )*) => { $(
        #[test]
        fn $name() { $case($json); }
    )* };
}
other_cases! {
    init_verb_no_shape_plain: no_shape_case, false;
    init_verb_no_shape_json: no_shape_case, true;
    init_verb_existing_plain: existing_case, false;
    init_verb_existing_json: existing_case, true;
}

#[test]
fn init_verb_from_subfolder_suggests_paths_relative_to_cwd() {
    let repo = pytest_repo();
    repo.write("sub/.gitkeep", "");
    repo.commit("fixture");
    let args = vec!["init".into(), "--no-learn".into()];
    let mut out = Vec::new();
    let mut err = Vec::new();
    let moot = crate::moot::MootEnv::default();
    let code = crate::run_main_env(
        &args,
        &crate::seam::Wired,
        &repo.0.join("sub"),
        None,
        None,
        None,
        None,
        0,
        &moot,
        &mut out,
        &mut err,
    );
    let out = String::from_utf8(out).unwrap();
    assert_eq!(code, 0, "{out} {}", String::from_utf8_lossy(&err));
    for path in ["jin.toml", "validation/jin/.gitkeep", ".gitattributes"] {
        assert!(repo.0.join(path).is_file(), "{path}");
    }
    assert_eq!(
        out.lines().last(),
        Some("next: git add ../jin.toml ../validation/jin ../.gitattributes, then: ccjin checks"),
    );
}

#[test]
fn init_verb_nested_unique_check() {
    let repo = Scratch::repo();
    let nested = "[[check]]\nid = \"sub-status\"\nkind = \"command\"\nrun = \"git status\"\n";
    repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo.write("sub/jin.toml", nested);
    repo.commit("fixture");
    let (code, out, err) = repo.run(&["init", "--no-learn"]);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(out, format!("wrote jin.toml (pytest): pytest\nmade validation/jin/\nadded {ATTR} to .gitattributes\nnext: {ADD_ALL}\n"));
    assert_eq!(fs::read(repo.0.join("sub/jin.toml")).unwrap(), nested.as_bytes());
    assert_eq!(repo.git(&["add", "-A"]).code, Some(0));
    let (code, out, err) = repo.run(&["checks", "--json"]);
    // A missing pytest program makes the check unavailable rather than invalid.
    assert_eq!(code, if procio::which("pytest").is_some() { 0 } else { 3 }, "{out} {err}");
    let checks: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(checks["problems"], json!([]));
    let ids: Vec<_> = checks["checks"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["pytest", "sub-status"]);
}

#[test]
fn init_verb_kept_untracked_check() {
    let repo = Scratch::repo();
    repo.write("README.txt", "fixture\n");
    repo.commit("fixture");
    repo.write("jin.toml", CHECK);
    let (code, out, err) = repo.run(&["init"]);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(out, format!("jin.toml is there already: not changed\nmade validation/jin/\nadded {ATTR} to .gitattributes\nnext: {ADD_ALL}\n"));
    let next = "git add jin.toml, then: ccjin checks";
    init(&repo, false, &format!("jin.toml is there already: not changed\nvalidation/jin/ is there already\n.gitattributes has {ATTR} already\nnothing changed\nnext: {next}\n"), json!(null));
    init(&repo, true, "", json!({"verb":"init", "check_file":"kept", "shapes":[], "checks":[], "notes":[], "why":null,
        "folder":"there", "gitattributes":"there", "run_log_line":false, "changed":false, "exit":0, "next":next}));
    assert_eq!(fs::read(repo.0.join("jin.toml")).unwrap(), CHECK.as_bytes());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn learning_repo() -> Scratch {
    let repo = Scratch::repo();
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"core\"]\n");
    repo.write("core/Cargo.toml", "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    repo.write("core/src/lib.rs", "pub fn a() {}\n");
    repo.write("core/tests/t.rs", "#[test] fn t() { std::fs::read(\"../fixtures/data.txt\").unwrap(); std::fs::read(\"../fixtures/st*r/data.txt\").unwrap(); std::fs::write(\"../learned-marker\", \"ran\").unwrap(); }\n");
    repo.write("fixtures/data.txt", "read");
    repo.write("fixtures/other.txt", "unread");
    repo.write("fixtures/st*r/data.txt", "read");
    repo.write("fixtures/st*r/other.txt", "unread");
    repo.write(".gitignore", "/target\n/Cargo.lock\n/learned-marker\n");
    repo.commit("learning fixture");
    repo
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn init_verb_learns_by_default() {
    let repo = learning_repo();
    // Built first, so init's learning runs compile nothing and make no second run; the second run after a cold build
    // is proved by init_learning_runs_a_cold_cargo_build_twice.
    let built = procio::run(&procio::Cmd {
        args: vec!["test".into(), "--no-run".into()],
        cwd: Some(repo.0.clone()),
        ..procio::Cmd::new("cargo")
    }).unwrap();
    assert_eq!(built.code, Some(0), "{built:?}");
    let cargo = procio::which("cargo").expect("cargo on PATH");
    let head = fs::read(&cargo).unwrap();
    let interpreter = head.strip_prefix(b"#!").and_then(|rest| {
        let line = String::from_utf8_lossy(rest.split(|b| *b == b'\n').next().unwrap_or_default()).into_owned();
        line.split_whitespace().next().map(std::path::PathBuf::from)
    });
    let protected = procio::under_protected_folder(&cargo);
    let drafted = cfg!(target_os = "macos")
        && (protected || interpreter.is_some_and(|i| procio::under_protected_folder(&i)));
    let (code, out, err) = repo.run(&["init"]);
    assert_eq!(code, 0, "{out} {err}");
    let text = fs::read_to_string(repo.0.join("jin.toml")).unwrap();
    assert!(!out.contains("learning run broke"), "{out}");
    assert!(repo.0.join("learned-marker").exists(), "{out}");
    if drafted {
        let fix = if protected {
            concat!(
                "start the tool by a path outside /usr/bin, /bin, /sbin and /System, ",
                "or make the learning run on Linux",
            )
        } else {
            "make the learning run on Linux"
        };
        for id in ["core-unit", "core-integration"] {
            let note = format!(
                "  note: check {id} is written as drafted: {} was not watched, so what it read was not seen: {fix}",
                cargo.display()
            );
            assert!(out.contains(&note), "{note}\n{out}");
        }
        assert!(!text.contains("also"), "{text}");
    } else {
        assert!(!out.contains("was not watched"), "{out}");
        let unit = text.split("[[check]]").find(|s| s.contains("\"core-unit\"")).unwrap();
        let integration = text.split("[[check]]").find(|s| s.contains("\"core-integration\"")).unwrap();
        assert!(!unit.contains("also"), "{unit}");
        assert!(integration.contains("also   = [\"fixtures/data.txt\"]"), "{integration}");
        assert!(out.contains("  note: check core-integration read fixtures/st*r/data.txt, which its cover leaves out; also cannot hold a path with * or ?: add \"fixtures\" to also"), "{out}");
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn init_verb_no_learn_runs_nothing() {
    let repo = learning_repo();
    let (code, out, err) = repo.run(&["init", "--no-learn"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(!fs::read_to_string(repo.0.join("jin.toml")).unwrap().contains("also"));
    assert!(!out.contains("  note:"), "{out}");
    assert!(!repo.0.join("learned-marker").exists());
}

/// A repository with a pytest configuration and one test file, `tests/test_a.py`, not yet committed.
fn pytest_repo() -> Scratch {
    let repo = Scratch::repo();
    repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo
}

/// The line and column, from 1, of the value `"pytest"` of the `id` key in the jin.toml text `text`.
fn pytest_id_at(text: &str) -> (usize, usize) {
    text.lines()
        .enumerate()
        .find_map(|(index, line)| {
            let value = line.strip_prefix("id")?.trim_start().strip_prefix('=')?.trim_start();
            (value == "\"pytest\"").then(|| (index + 1, line.len() - value.len() + 1))
        })
        .unwrap_or_else(|| panic!("no id = \"pytest\" in {text}"))
}

#[test]
fn init_verb_clash_leaves_disk_unchanged() {
    // The pytest id's place comes from the jin.toml init writes where nothing clashes, so the header above it may
    // change length.
    let clean = pytest_repo();
    clean.commit("fixture");
    let (code, out, err) = clean.run(&["init"]);
    assert_eq!(code, 0, "{out} {err}");
    let (line, col) = pytest_id_at(&fs::read_to_string(clean.0.join("jin.toml")).unwrap());
    let repo = pytest_repo();
    repo.write("sub/jin.toml", "[[check]]\nid = \"pytest\"\nkind = \"command\"\nrun = \"git status\"\n");
    repo.commit("fixture");
    let before = repo.git(&["status", "--porcelain"]);
    let (code, out, err) = repo.run(&["init"]);
    assert_eq!(code, 2, "{out} {err}");
    assert!(
        out.lines().any(|l| l
            == format!(
                "jin.toml:{line}:{col}  the id `pytest` is used twice: here and at sub/jin.toml:2:6  give each check its \
                 own id"
            )),
        "{out}"
    );
    assert!(!repo.0.join("jin.toml").exists());
    assert!(!repo.0.join("validation/jin").exists());
    assert!(!repo.0.join(".gitattributes").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]).stdout, before.stdout);
}

/// Spec s4, s8: init learns from both runs of a cold cargo build on macOS. The first run's linker is unwatched, so
/// learning from it alone would write the check as drafted with no also; from both, `core` gets its fixture's folder
/// (spec s8: every tracked file in `fixtures` was read and left out, so the folder is named).
#[cfg(target_os = "macos")]
#[test]
fn init_learning_runs_a_cold_cargo_build_twice() {
    let repo = Scratch::repo();
    super::learn_verb_tests::cold_cargo_workspace(&repo);
    repo.commit("cold cargo learning fixture");
    // RUSTC_WRAPPER empty, so no wrapper sits between cargo and rustc; CARGO_TARGET_DIR inside the repository, since
    // the team's shared one would make fixtures with the same package name share one test binary.
    let text = format!(concat!(
        "[[check]]\nid = \"core\"\nkind = \"test\"\nrunner = \"cargo\"\n",
        "run = {:?}\ncovers = \"package\"\npackage = \"core\"\nenv = {{ RUSTC_WRAPPER = \"\", CARGO_TARGET_DIR = \"target\" }}\n",
    ), [env!("CARGO"), "test", "-p", "core"]);
    let listed = repo.git(&["ls-files"]);
    let tracked = String::from_utf8(listed.stdout).unwrap();
    let in_repo = |p: &str| tracked.lines().any(|line| line == p);
    let (also, notes) = crate::seam::learn_proposal(&repo.0, &text, &in_repo).unwrap();
    let expected: std::collections::BTreeMap<String, Vec<String>> =
        [("core".to_string(), vec!["fixtures".to_string()])].into();
    assert_eq!(also, expected, "{notes:?}");
    assert!(notes.iter().all(|note| !note.contains("was not watched")), "{notes:?}");
    assert_eq!(fs::read_to_string(repo.0.join("learn-runs")).unwrap(), "ran\nran\n");
}
