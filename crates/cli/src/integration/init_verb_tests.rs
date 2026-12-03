use std::fs;

use serde_json::{json, Value};

use super::scratch_repo::{Scratch, CHECK};

const ATTR: &str = "validation/jin/** -diff";
const WHY: &str = "no Cargo.toml and no pytest configuration (pyproject.toml [tool.pytest.ini_options], pytest.ini, setup.cfg [tool:pytest], tox.ini [pytest] or conftest.py) at the top of the repository";
const ADD_ALL: &str = "git add jin.toml validation/jin .gitattributes, then: ccjin checks";
const ADD_EXISTING: &str = "git add validation/jin .gitattributes, then: ccjin checks";

fn init(repo: &Scratch, json_output: bool, text: &str, expected: Value) {
    let args: &[&str] = if json_output { &["init", "--json"] } else { &["init"] };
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
    ), json!({"verb":"init", "check_file":"written", "shapes":[shape], "checks":ids,
        "why":null, "folder":"made", "gitattributes":"added", "changed":true, "exit":0, "next":ADD_ALL}));
    let paths = ["jin.toml", ".gitattributes", "validation/jin/.gitkeep"];
    let before: Vec<_> = paths.iter().map(|path| fs::read(repo.0.join(path)).unwrap()).collect();
    assert_eq!(before[1], b"validation/jin/** -diff\n");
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
    let kept = "jin.toml is there already: not changed\nvalidation/jin/ is there already\n.gitattributes has validation/jin/** -diff already\nnothing changed\nnext: ccjin checks\n";
    let kept_json = json!({"verb":"init", "check_file":"kept", "shapes":[], "checks":[], "why":null,
        "folder":"there", "gitattributes":"there", "changed":false, "exit":0, "next":"ccjin checks"});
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

fn no_shape_case(json_output: bool) {
    let repo = Scratch::repo();
    repo.write("README.txt", "nothing to detect\n");
    repo.commit("fixture");
    init(&repo, json_output, &format!(
        "wrote no jin.toml: {WHY}\nmade validation/jin/\nadded {ATTR} to .gitattributes\nnext: write jin.toml by hand\n"
    ), json!({"verb":"init", "check_file":"no shape", "shapes":[], "checks":[], "why":WHY,
        "folder":"made", "gitattributes":"added", "changed":true, "exit":0, "next":"write jin.toml by hand"}));
    assert!(!repo.0.join("jin.toml").exists());
    assert!(repo.0.join("validation/jin/.gitkeep").is_file());
    assert_eq!(fs::read(repo.0.join(".gitattributes")).unwrap(), b"validation/jin/** -diff\n");
}

fn existing_case(json_output: bool) {
    let repo = Scratch::repo();
    repo.write("jin.toml", CHECK);
    repo.write(".gitattributes", "*.png binary");
    repo.commit("fixture");
    init(&repo, json_output, &format!(
        "jin.toml is there already: not changed\nmade validation/jin/\nadded {ATTR} to .gitattributes\nnext: {ADD_EXISTING}\n"
    ), json!({"verb":"init", "check_file":"kept", "shapes":[], "checks":[], "why":null,
        "folder":"made", "gitattributes":"added", "changed":true, "exit":0, "next":ADD_EXISTING}));
    assert_eq!(fs::read(repo.0.join("jin.toml")).unwrap(), CHECK.as_bytes());
    assert_eq!(fs::read(repo.0.join(".gitattributes")).unwrap(), b"*.png binary\nvalidation/jin/** -diff\n");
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
fn init_verb_nested_unique_check() {
    let repo = Scratch::repo();
    let nested = "[[check]]\nid = \"sub-status\"\nkind = \"command\"\nrun = \"git status\"\n";
    repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo.write("sub/jin.toml", nested);
    repo.commit("fixture");
    let (code, out, err) = repo.run(&["init"]);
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
    init(&repo, true, "", json!({"verb":"init", "check_file":"kept", "shapes":[], "checks":[], "why":null,
        "folder":"there", "gitattributes":"there", "changed":false, "exit":0, "next":next}));
    assert_eq!(fs::read(repo.0.join("jin.toml")).unwrap(), CHECK.as_bytes());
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
