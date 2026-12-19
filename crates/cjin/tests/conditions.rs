// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;

use cjin_under_test::cjin_under_test;
use scratch_ting::ScratchTing;
use std::process::Command;

fn cjin(ting: &ScratchTing) -> Command {
    cjin_under_test(&ting.cjin())
}

#[test]
fn version_and_help_identify_the_cargo_release() {
    let ting = ScratchTing::new();
    for flag in ["--version", "--help"] {
        let output = cjin(&ting).arg(flag).output().unwrap();
        assert!(output.status.success(), "{flag}: {output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let mut lines = text.lines();
        let mut header = lines.next().unwrap().split_whitespace();
        assert_eq!(header.next(), Some("cjin"));
        assert_eq!(header.next(), Some(env!("CARGO_PKG_VERSION")));
        if flag == "--help" {
            assert!(lines.any(|line| line.contains("tests-for")));
        } else {
            assert!(lines.next().is_none());
        }
    }
}

#[test]
fn level_without_a_word_is_refused() {
    let ting = ScratchTing::new();
    let bad = cjin(&ting).args(["prove", "--level"]).output().unwrap();
    assert_eq!(bad.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("--level needs a level"));
}

#[test]
fn base_without_a_revision_is_refused_and_runs_nothing() {
    let ting = ScratchTing::new();
    for args in [&["prove", "--base"][..], &["prove", "--base", "--plan"]] {
        let bad = cjin(&ting).args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(3), "{args:?}");
        assert!(String::from_utf8_lossy(&bad.stderr).contains("--base needs a revision"), "{args:?}");
    }
}

#[test]
fn prove_needs_a_level_and_full_needs_a_reason() {
    let ting = ScratchTing::new();
    for (args, needle) in [
        (&["prove"][..], "prove needs --level <word>"),
        (&["prove", "--plan"], "prove needs --level <word>"),
        (&["prove", "--level", "zut", "--full"], "--full needs --because"),
        (&["prove", "--level", "zut", "--because", "why"], "--full needs --because"),
        (&["prove", "--level", "zut", "--zone"], "--zone needs a zone"),
    ] {
        let bad = cjin(&ting).args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(3), "{args:?}");
        assert!(String::from_utf8_lossy(&bad.stderr).contains(needle), "{args:?}: {bad:?}");
    }
}

#[test]
fn proven_needs_a_level_and_show_takes_no_flag() {
    let ting = ScratchTing::new();
    let proven = cjin(&ting).args(["proven"]).output().unwrap();
    assert_eq!(proven.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&proven.stderr).contains("proven needs --level <word>"), "{proven:?}");
    let show = cjin(&ting).args(["show", "--gaps"]).output().unwrap();
    assert_eq!(show.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&show.stderr).contains("show does not take --gaps"), "{show:?}");
}

#[test]
fn within_and_jobs_need_a_value_they_can_use() {
    let ting = ScratchTing::new();
    for (args, needle) in [
        (&["prove", "--level", "zut", "--within"][..], "--within needs a time"),
        (&["prove", "--level", "zut", "--within", "soon"], "--within takes a time such as 150s"),
        (&["prove", "--level", "zut", "--jobs", "0"], "--jobs takes a whole number from 1 up"),
    ] {
        let bad = cjin(&ting).args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(3), "{args:?}");
        assert!(String::from_utf8_lossy(&bad.stderr).contains(needle), "{args:?}: {bad:?}");
    }
}

#[test]
fn r67_every_verb_explains_itself() {
    let ting = ScratchTing::new();
    let all = cjin(&ting).arg("--help").output().unwrap();
    let text = String::from_utf8_lossy(&all.stdout);
    for part in ["--within <time>", "--jobs <n>", "--include-ignored", "--undeclared", "new-test", "tests-for", "forget", "proven", "show"] {
        assert!(text.contains(part), "cjin --help omits {part}: {text}");
    }
    let nowhere = tempfile::tempdir().unwrap();
    for (verb, part) in [("prove", "--within <time>"), ("prove", "--include-ignored"),("proven", "--zone <name>"), ("tests-for", "<file>"), ("forget", "--because"),
        ("new-test", "--print"), ("init", "--undeclared"), ("show", "findings")] {
        let out = cjin(&ting).current_dir(nowhere.path()).args([verb, "--help"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{verb} --help: {out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains(part), "{verb} --help: {out:?}");
    }
}

#[test]
fn r67_a_jin_1_file_is_refused_with_the_steps_and_r63_no_levels_with_the_line() {
    let ting = ScratchTing::new();
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    for args in [&["init", "-q"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "--allow-empty", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    std::fs::write(top.join("jin.toml"), "[[check]]\nid = \"all\"\nkind = \"command\"\nrun = \"make test\"\n").unwrap();
    let out = cjin(&ting).current_dir(top).args(["prove", "--level", "zut", "--plan"]).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    for part in ["git mv jin.toml jin1.toml", "[[runner]]\nname = \"rs\"\nkind = \"cargo\"", "Run cjin init", "cjin init --undeclared"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    std::fs::write(top.join("jin.toml"), "[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n").unwrap();
    for args in [&["prove", "--level", "zut", "--plan"][..], &["proven", "--level", "zut"], &["new-test", "tests/test_a.py", "--level", "zut"]] {
        let out = cjin(&ting).current_dir(top).args(args).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(3), "{args:?}: {out:?}");
        assert!(said.contains("lists no levels") && said.contains("levels = [\"zut\", \"zit\", \"rit\"]"), "{args:?}: {said}");
    }
}

#[test]
fn tests_for_respects_the_levels() {
    let ting = ScratchTing::new();
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    std::fs::write(top.join("jin.toml"), "[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let run = |args: &[&str]| cjin(&ting).current_dir(top).args(args).output().unwrap();
    let out = run(&["tests-for", "z/a.py"]);
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("levels = [\"zut\", \"zit\", \"rit\"]"), "{out:?}");
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    let out = run(&["tests-for", "z/a.py", "--level", "top"]);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("--level takes one of jin.toml's levels"), "{out:?}");
    assert!(said.contains("tool fault: usage; slower path:"), "{out:?}");
}
