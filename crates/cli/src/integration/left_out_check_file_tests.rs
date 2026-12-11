use std::fs;
use std::path::Path;

use serde_json::Value;

use super::reproduce_verb_support_tests::{check, invoke, receipt_paths};
use super::scratch_repo::Scratch;
use super::shell_words::shell_words;
#[cfg(unix)]
use super::wuji_child::wuji_child;

#[cfg(unix)]
#[test]
fn cone_file_fixes_are_pasteable_in_sh() {
    if !super::child_path::child_path(
        "integration::left_out_check_file_tests::cone_file_fixes_are_pasteable_in_sh", false,
    ) {
        return;
    }
    for (folder, expected) in [
        ("st*r", "git sparse-checkout add --skip-checks lib 'st*r'"),
        (r"b\s", r"git sparse-checkout add --skip-checks 'b\s' lib"),
    ] {
        let repo = Scratch::repo();
        let run = shell_words("exit 0", "exit 0");
        repo.write("jin.toml", &format!(
            "[[check]]\nid = \"plain\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"lib/a.txt\"]\n"
        ));
        repo.write(&format!("{folder}/jin.toml"), &format!(
            "[[check]]\nid = \"special\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"a.txt\"]\n"
        ));
        repo.write("in/keep.txt", "keep\n");
        for path in [
            "lib/a.txt".to_owned(), "lib/b.txt".to_owned(), format!("{folder}/a.txt"), format!("{folder}/b.txt"),
        ] {
            repo.write(&path, "tracked\n");
        }
        repo.commit("cone file fixture");
        let sparse = repo.git(&["sparse-checkout", "set", "--cone", "in"]);
        assert_eq!(sparse.code, Some(0), "{folder}: {sparse:?}");
        for path in ["lib/a.txt".to_owned(), format!("{folder}/a.txt")] {
            assert!(!repo.0.join(&path).exists(), "{path}");
        }

        let (code, out, err) = repo.run(&["run", "plain", "special", "--json"]);
        assert_eq!(code, 2, "{folder}: {out} {err}");
        let answer: Value = serde_json::from_str(&out).unwrap();
        let next = answer["next"].as_str().unwrap();
        assert_eq!(next, expected, "{folder}: {out}");
        let added = super::run_printed_in_sh::run_printed_in_sh(Path::new("/bin/sh"), next, &repo.0);
        assert_eq!(added.code, Some(0), "{folder}: {added:?}");
        for path in ["lib/a.txt".to_owned(), format!("{folder}/a.txt")] {
            assert!(repo.0.join(&path).is_file(), "{path}");
        }
        eprintln!("{folder}: passed");
    }
}

fn nested_repo() -> Scratch {
    let repo = Scratch::repo();
    let run = shell_words("exit 0", "exit 0");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"top\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"in\"]\n"
    ));
    repo.write("out/jin.toml", &format!(
        "[[check]]\nid = \"nested\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"data.txt\"]\n"
    ));
    repo.write("in/data.txt", "in\n");
    repo.write("out/data.txt", "out\n");
    repo.write(".gitignore", "/.jin/\n");
    repo.commit("checks fixture");
    repo
}

fn ids(answer: &Value) -> Vec<&str> {
    answer["checks"].as_array().unwrap().iter().map(|check| check["id"].as_str().unwrap()).collect()
}

// Not on Windows: its fix follows the PATH wuji_child sets, made of symlinks.
#[cfg(unix)]
#[test]
fn left_out_nested_check_file_is_read() {
    let Some(wuji) = wuji_child("integration::left_out_check_file_tests::left_out_nested_check_file_is_read") else {
        return;
    };
    let repo = nested_repo();
    let sparse = repo.git(&["sparse-checkout", "set", "--cone", "in"]);
    assert_eq!(sparse.code, Some(0), "{sparse:?}");
    assert!(repo.0.join("jin.toml").is_file());
    assert!(!repo.0.join("out/jin.toml").exists());
    let d = crate::seam::declared_checks(&repo.0).unwrap();
    assert!(d.files.iter().any(|f| f.path == "out/jin.toml"), "{:?}", d.files);

    for verb in ["checks", "status"] {
        let (code, out, err) = repo.run(&[verb, "--json"]);
        assert_eq!(code, if verb == "checks" { 0 } else { 6 }, "{out} {err}");
        let answer: Value = serde_json::from_str(&out).unwrap();
        let mut actual = ids(&answer);
        actual.sort();
        assert_eq!(actual, ["nested", "top"], "{verb}: {out}");
    }
    let (code, out, err) = repo.run(&["run", "top", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    for verb in ["run", "learn"] {
        let (code, out, err) = repo.run(&[verb, "nested", "--json"]);
        assert_eq!(code, 2, "{verb}: {out} {err}");
        let answer: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(answer["error"], "not checked out", "{out}");
        assert_eq!(answer["paths"], serde_json::json!(["out"]), "{out}");
        assert_eq!(answer["checks_by_path"], serde_json::json!({"out": ["nested"]}), "{out}");
        // In a git folder the form depends on whether Wuji is installed (spec s8): the child's PATH decides.
        let want = if wuji { "ccwuji need out" } else { "git sparse-checkout add out" };
        assert_eq!(answer["next"], want, "{out}");
    }
}

#[cfg(unix)]
#[test]
fn left_out_fix_from_subfolder_is_pasteable() {
    if !super::child_path::child_path(
        "integration::left_out_check_file_tests::left_out_fix_from_subfolder_is_pasteable", false,
    ) {
        return;
    }
    let repo = nested_repo();
    let sparse = repo.git(&["sparse-checkout", "set", "--cone", "in"]);
    assert_eq!(sparse.code, Some(0), "{sparse:?}");
    assert!(!repo.0.join("out").exists());
    let args = vec!["run".into(), "nested".into(), "--json".into()];
    let mut out = Vec::new();
    let mut err = Vec::new();
    let cwd = repo.0.join("in");
    let moot = crate::moot::MootEnv::default();
    let code = crate::run_main_env(
        &args,
        &crate::seam::Wired,
        &cwd,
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
    assert_eq!(code, 2, "{out} {}", String::from_utf8_lossy(&err));
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["paths"], serde_json::json!(["out"]), "{out}");
    assert_eq!(answer["next"], "git sparse-checkout add ../out", "{out}");
    let added = super::run_printed_step::run_printed_step(answer["next"].as_str().unwrap(), &cwd);
    assert_eq!(added.code, Some(0), "{added:?}");
    assert!(repo.0.join("out/data.txt").is_file());
}

#[cfg(unix)]
#[test]
fn non_cone_left_out_fix_from_two_levels_down_is_pasteable() {
    if !super::child_path::child_path(
        "integration::left_out_check_file_tests::non_cone_left_out_fix_from_two_levels_down_is_pasteable", false,
    ) {
        return;
    }
    let repo = nested_repo();
    repo.write("in/sub/keep.txt", "keep\n");
    repo.write("deep/out/data.txt", "deep\n");
    repo.commit("non-cone fixture");
    let sparse = repo.git(&["sparse-checkout", "set", "--no-cone", "/jin.toml", "/in/"]);
    assert_eq!(sparse.code, Some(0), "{sparse:?}");
    let cwd = repo.0.join("in/sub");
    assert!(cwd.join("keep.txt").is_file());
    assert!(!repo.0.join("out/data.txt").exists());
    assert!(!repo.0.join("deep/out/data.txt").exists());

    let args = vec!["run".into(), "nested".into(), "--json".into()];
    let mut out = Vec::new();
    let mut err = Vec::new();
    let moot = crate::moot::MootEnv::default();
    let code = crate::run_main_env(
        &args,
        &crate::seam::Wired,
        &cwd,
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
    assert_eq!(code, 2, "{out} {}", String::from_utf8_lossy(&err));
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["paths"], serde_json::json!(["out"]), "{out}");
    assert_eq!(answer["next"], "git -C ../.. sparse-checkout add /out", "{out}");
    let added = super::run_printed_step::run_printed_step(answer["next"].as_str().unwrap(), &cwd);
    assert_eq!(added.code, Some(0), "{added:?}");
    assert!(repo.0.join("out/jin.toml").is_file());
    assert!(repo.0.join("out/data.txt").is_file());
    assert!(!repo.0.join("deep/out/data.txt").exists());
}

fn pasted_non_cone_fix_brings_in_exactly_its_paths(
    sh: &Path, folders: &[(&str, &str, &str)], paths: &[&str], next: &str,
) {
    let repo = Scratch::repo();
    let run = shell_words("exit 0", "exit 0");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"top\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"in\"]\n"
    ));
    repo.write("in/sub/keep.txt", "keep\n");
    repo.write("!bang/jin.toml", &format!(
        "[[check]]\nid = \"bang\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"data.txt\"]\n"
    ));
    repo.write("!bang/data.txt", "bang\n");
    for (folder, id, decoy) in folders {
        repo.write(&format!("{folder}/jin.toml"), &format!(
            "[[check]]\nid = {id:?}\nkind = \"command\"\nrun = {run:?}\ncovers = [\"wanted.txt\"]\n"
        ));
        repo.write(&format!("{folder}/wanted.txt"), "wanted\n");
        repo.write(&format!("{decoy}/data.txt"), "decoy\n");
    }
    repo.commit("non-cone special names fixture");
    let sparse = repo.git(&[
        "sparse-checkout", "set", "--no-cone", "/jin.toml", "/in/", "/!bang/data.txt",
    ]);
    assert_eq!(sparse.code, Some(0), "{sparse:?}");
    let cwd = repo.0.join("in/sub");
    assert!(cwd.join("keep.txt").is_file());
    assert!(repo.0.join("!bang/data.txt").is_file());
    assert!(!repo.0.join("!bang/jin.toml").exists());
    for (folder, _, decoy) in folders {
        assert!(!repo.0.join(folder).join("wanted.txt").exists());
        assert!(!repo.0.join(decoy).join("data.txt").exists());
    }

    let mut args = vec!["run".to_owned(), "bang".to_owned()];
    args.extend(folders.iter().map(|(_, id, _)| (*id).to_owned()));
    args.push("--json".to_owned());
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = crate::run_main_env(
        &args, &crate::seam::Wired, &cwd, None, None, None, None, 0,
        &crate::moot::MootEnv::default(), &mut out, &mut err,
    );
    let out = String::from_utf8(out).unwrap();
    assert_eq!(code, 2, "{out} {}", String::from_utf8_lossy(&err));
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["paths"], serde_json::json!(paths), "{out}");
    assert_eq!(answer["next"], next, "{out}");
    let added = super::run_printed_in_sh::run_printed_in_sh(sh, answer["next"].as_str().unwrap(), &cwd);
    assert_eq!(added.code, Some(0), "{added:?}");
    assert!(repo.0.join("!bang/jin.toml").is_file());
    for (folder, _, decoy) in folders {
        assert!(repo.0.join(folder).join("wanted.txt").is_file());
        assert!(!repo.0.join(decoy).join("data.txt").exists());
    }
}

#[cfg(unix)]
#[test]
fn jj_dash_led_left_out_fix_is_pasteable_in_sh() {
    if procio::which("jj").is_none() {
        eprintln!("skipping: jj is not on PATH");
        return;
    }
    let repo = Scratch::repo();
    let run = shell_words("exit 0", "exit 0");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"dash\"\nkind = \"command\"\nrun = {run:?}\ncovers = [\"-x\"]\n"
    ));
    repo.write("-x/data.txt", "tracked\n");
    repo.commit("jj sparse fixture");
    repo.write(".git/jj-test-config.toml", "[user]\nname = \"zit\"\nemail = \"zit@example.invalid\"\n");
    for args in [
        &["git", "init", "--colocate"][..],
        &["sparse", "set", "--clear", "--add", "jin.toml"][..],
    ] {
        let output = procio::run(&procio::Cmd {
            args: args.iter().map(|arg| (*arg).into()).collect(),
            cwd: Some(repo.0.clone()),
            env: vec![
                ("HOME".into(), repo.0.clone().into_os_string()),
                ("XDG_CONFIG_HOME".into(), repo.0.join(".git/test-xdg").into_os_string()),
                ("JJ_CONFIG".into(), repo.0.join(".git/jj-test-config.toml").into_os_string()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                ("GIT_CONFIG_GLOBAL".into(), repo.0.join(".git/no-global-config").into_os_string()),
            ],
            env_remove: vec!["GIT_DIR".into(), "GIT_WORK_TREE".into(), "GIT_INDEX_FILE".into()],
            ..procio::Cmd::new("jj")
        }).unwrap();
        assert_eq!(output.code, Some(0), "{args:?}: {output:?}");
    }
    assert!(repo.0.join("jin.toml").is_file());
    assert!(!repo.0.join("-x/data.txt").exists());
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 2, "{out} {err}");
    let next = out.lines().last().unwrap().strip_prefix("next: ").unwrap();
    let added = super::run_printed_in_sh::run_printed_in_sh(Path::new("/bin/sh"), next, &repo.0);
    assert_eq!(added.code, Some(0), "{added:?}; next: {next}");
    assert!(repo.0.join("-x/data.txt").is_file());
    assert_eq!(next, "jj sparse set --add=-x");
}

#[cfg(unix)]
#[test]
fn non_cone_special_names_fix_is_pasteable_in_sh() {
    if !super::child_path::child_path(
        "integration::left_out_check_file_tests::non_cone_special_names_fix_is_pasteable_in_sh", false,
    ) {
        return;
    }
    pasted_non_cone_fix_brings_in_exactly_its_paths(
        Path::new("/bin/sh"),
        &[("o*t", "star", "oat"), ("it's[1]", "bracket", "it's1")],
        &["!bang/jin.toml", "it's[1]", "o*t"],
        r"git -C ../.. sparse-checkout add '\!bang/jin.toml' '/it'\''s\[1]' '/o\*t'",
    );
}

#[cfg(windows)]
#[test]
fn non_cone_special_names_fix_is_pasteable_in_sh_on_windows() {
    let Some(sh) = procio::which("sh") else {
        eprintln!("skipping: sh is not on PATH");
        return;
    };
    if procio::which("ccwuji").is_some() {
        eprintln!("skipping: ccwuji is on PATH");
        return;
    }
    pasted_non_cone_fix_brings_in_exactly_its_paths(
        &sh,
        &[("it's[1]", "bracket", "it's1")],
        &["!bang/jin.toml", "it's[1]"],
        r"git -C ../.. sparse-checkout add '\!bang/jin.toml' '/it'\''s\[1]'",
    );
}

// Not on Windows: its fix follows the PATH wuji_child sets, made of symlinks.
#[cfg(unix)]
#[test]
fn selected_check_refuses_when_only_its_check_file_is_left_out() {
    let Some(wuji) = wuji_child(
        "integration::left_out_check_file_tests::selected_check_refuses_when_only_its_check_file_is_left_out",
    ) else {
        return;
    };
    let repo = nested_repo();
    let sparse = repo.git(&[
        "sparse-checkout", "set", "--no-cone", "/jin.toml", "/in/", "/out/data.txt",
    ]);
    assert_eq!(sparse.code, Some(0), "{sparse:?}");
    assert!(repo.0.join("out/data.txt").is_file());
    assert!(!repo.0.join("out/jin.toml").exists());

    for verb in ["run", "learn"] {
        let (code, out, err) = repo.run(&[verb, "nested", "--json"]);
        assert_eq!(code, 2, "{verb}: {out} {err}");
        let answer: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(answer["error"], "not checked out", "{out}");
        assert_eq!(answer["paths"], serde_json::json!(["out/jin.toml"]), "{out}");
        assert_eq!(answer["checks_by_path"], serde_json::json!({"out/jin.toml": ["nested"]}), "{out}");
        // In a git folder the form depends on whether Wuji is installed (spec s8): the child's PATH decides.
        let want = if wuji { "ccwuji need out/jin.toml" } else { "git sparse-checkout add out/jin.toml" };
        assert_eq!(answer["next"], want, "{out}");
    }
}

#[test]
fn init_keeps_left_out_top_check_file() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"existing\"\nkind = \"command\"\nrun = \"git status\"\n");
    repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo.commit("init fixture");
    let sparse = repo.git(&["sparse-checkout", "set", "--no-cone", "/pyproject.toml", "/tests/"]);
    assert_eq!(sparse.code, Some(0), "{sparse:?}");
    assert!(!repo.0.join("jin.toml").exists());

    let (code, out, err) = repo.run(&["init", "--json", "--no-learn"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["check_file"], "kept", "{out}");
    assert!(
        !answer["next"].as_str().unwrap().split_whitespace().any(|word| word.trim_end_matches(',') == "jin.toml"),
        "{out}"
    );
    assert!(!repo.0.join("jin.toml").exists(), "{out}");
}

#[test]
fn deleted_check_file_is_not_read() {
    let repo = nested_repo();
    fs::remove_file(repo.0.join("out/jin.toml")).unwrap();
    let (code, out, err) = repo.run(&["checks", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(ids(&answer), ["top"], "{out}");

    fs::remove_file(repo.0.join("jin.toml")).unwrap();
    let (code, out, err) = repo.run(&["init", "--json", "--no-learn"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert!(matches!(answer["check_file"].as_str(), Some("written") | Some("no shape")), "{out}");
}

#[test]
fn listing_failed_check_file_missing() {
    #[cfg(unix)]
    if !super::child_path::child_path(
        "integration::left_out_check_file_tests::listing_failed_check_file_missing",
        true,
    ) {
        return;
    }
    let repo = nested_repo();
    fs::remove_file(repo.0.join("out/jin.toml")).unwrap();
    fs::create_dir(repo.0.join(".jj")).unwrap();
    let (code, out, err) = repo.run(&["checks", "--json"]);
    assert_eq!(code, 5, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    // JSON.md: exit 5 names every check file ccjin could not check, here the one missing while the listing fails.
    assert_eq!(answer["problems"].as_array().map(Vec::len), Some(1), "{out}");
    assert_eq!(answer["problems"][0]["file"], "out/jin.toml", "{out}");
}

#[cfg(unix)]
#[test]
fn failed_listing_check_problems_take_precedence() {
    if !super::child_path::child_path(
        "integration::left_out_check_file_tests::failed_listing_check_problems_take_precedence",
        true,
    ) {
        return;
    }
    super::jj_missing_verb_tests::problems_before_failed_listing();
}

#[test]
fn init_listing_failed_top_check_file_missing() {
    #[cfg(unix)]
    if !super::child_path::child_path(
        "integration::left_out_check_file_tests::init_listing_failed_top_check_file_missing",
        true,
    ) {
        return;
    }
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"existing\"\nkind = \"command\"\nrun = \"git status\"\n");
    repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo.commit("init fixture");
    fs::remove_file(repo.0.join("jin.toml")).unwrap();
    fs::create_dir(repo.0.join(".jj")).unwrap();
    let (code, out, err) = repo.run(&["init", "--json", "--no-learn"]);
    assert_eq!(code, 5, "{out} {err}");
    assert!(!repo.0.join("jin.toml").exists(), "{out}");
}

#[test]
fn reproduce_with_failed_listing_says_why() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &check());
    repo.write(".gitignore", "/.jin/\n");
    repo.commit("measure fixture");
    let (code, out, err) = invoke(&repo, &home, &["run", "speed", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let paths = receipt_paths(&repo, "validation/jin/speed");
    assert_eq!(paths.len(), 1, "{paths:?}");
    let id = paths[0].file_stem().unwrap().to_str().unwrap().to_owned();
    repo.commit("initial receipt");
    fs::create_dir(repo.0.join(".jj")).unwrap();

    let (code, out, err) = invoke(&repo, &home, &["reproduce", &id, "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(answer["agreed"], true, "{out}");
    let receipt = answer["check"]["receipt"].as_str().unwrap();
    assert!(repo.0.join(format!(".jin/receipts/speed/{receipt}.json")).is_file(), "{out}");
    assert!(answer["check"]["notes"].as_array().unwrap().iter().any(|note| {
        note.as_str().is_some_and(|note| note.starts_with(concat!(
            "kept in the store only: ccjin cannot tell whether the code it ran is the folder's own code now: ",
            "could not tell which paths are absent from the folder: could not read the jj workspace's sparse patterns: "
        )))
    }), "{out}");
}
