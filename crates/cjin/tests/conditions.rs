// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;

use cjin_under_test::cjin_under_test;
use scratch_ting::ScratchTing;
use std::process::Command;

fn cjin(ting: &ScratchTing) -> Command {
    let mut command = cjin_under_test(&ting.cjin());
    command.env("CCTING_STATE_DIR", ting.wrapper().parent().unwrap().parent().unwrap().join("ting"));
    command
}

fn fake_ting() -> ScratchTing {
    let ting = ScratchTing::new();
    std::fs::write(ting.wrapper(), "#!/bin/sh\ncase \"$1\" in\n --version) echo '1.0.1 (fixture)' ;;\n tests) echo '{\"tests\":[]}' ;;\n affected) cat >/dev/null; echo '{\"affectedTests\":[],\"testLevels\":{},\"uncertainTests\":[],\"completeness\":{\"complete\":true,\"reasons\":[]},\"staleFiles\":[]}' ;;\n *) exit 2 ;;\nesac\n").unwrap();
    ting
}

#[test]
fn version_and_help_identify_the_cargo_release() {
    let ting = fake_ting();
    for flag in ["--version", "--help"] {
        let output = cjin(&ting).arg(flag).output().unwrap();
        assert!(output.status.success(), "{flag}: {output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let (header, tail) = text.split_once('\n').unwrap();
        let build = header.strip_prefix(concat!("cjin ", env!("CARGO_PKG_VERSION"), " ("))
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or_else(|| panic!("{flag}: {header}"));
        let lower_hex = |hex: &str, len| hex.len() == len && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        match option_env!("CJIN_BUILD") {
            Some(id) if lower_hex(id, 12) => assert_eq!(build, id, "{flag}: {header}"),
            _ => assert!(build.strip_prefix("exe-").is_some_and(|hex| lower_hex(hex, 24)), "{flag}: {header}"),
        }
        let mut lines = tail.lines();
        if flag == "--help" {
            assert!(lines.any(|line| line.contains("tests-for")));
        } else {
            assert!(lines.next().is_none());
        }
    }
}

#[test]
fn level_without_a_word_is_a_usage_fault() {
    let ting = fake_ting();
    let bad = cjin(&ting).args(["prove", "--level"]).output().unwrap();
    assert_eq!(bad.status.code(), Some(4), "{bad:?}");
    let stderr = String::from_utf8_lossy(&bad.stderr);
    let last = stderr.lines().last().unwrap();
    assert!(last.contains("tool fault: usage;") && stderr.contains("--level needs a level") && last.contains("slower path:"), "{stderr}");
}

#[test]
fn base_without_a_revision_is_a_usage_fault_and_runs_nothing() {
    let ting = fake_ting();
    for args in [&["prove", "--base"][..], &["prove", "--base", "--plan"]] {
        let bad = cjin(&ting).args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(4), "{args:?}: {bad:?}");
        let stderr = String::from_utf8_lossy(&bad.stderr);
        let last = stderr.lines().last().unwrap();
        assert!(last.contains("tool fault: usage;") && stderr.contains("--base needs a revision") && last.contains("slower path:"), "{args:?}: {stderr}");
    }
}

#[test]
fn prove_needs_a_level_and_full_needs_a_reason() {
    let ting = fake_ting();
    for (args, needle) in [
        (&["prove"][..], "prove needs --level <word>"),
        (&["prove", "--plan"], "prove needs --level <word>"),
        (&["prove", "--level", "zut", "--full"], "--full needs --because"),
        (&["prove", "--level", "zut", "--because", "why"], "--full needs --because"),
        (&["prove", "--level", "zut", "--zone"], "--zone needs a zone"),
    ] {
        let bad = cjin(&ting).args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(4), "{args:?}: {bad:?}");
        let stderr = String::from_utf8_lossy(&bad.stderr);
        let last = stderr.lines().last().unwrap();
        assert!(last.contains("tool fault: usage;") && stderr.contains(needle) && last.contains("slower path:"), "{args:?}: {stderr}");
    }
}

#[test]
fn proven_needs_a_level_and_show_takes_no_flag() {
    let ting = fake_ting();
    for (args, needle) in [(&["proven"][..], "proven needs --level <word>"), (&["show", "--gaps"], "show does not take --gaps")] {
        let out = cjin(&ting).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(4), "{args:?}: {out:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        let last = stderr.lines().last().unwrap();
        assert!(last.contains("tool fault: usage;") && stderr.contains(needle) && last.contains("slower path:"), "{args:?}: {stderr}");
    }
}

#[test]
fn within_and_jobs_need_a_value_they_can_use() {
    let ting = fake_ting();
    for (args, needle) in [
        (&["prove", "--level", "zut", "--within"][..], "--within needs a time"),
        (&["prove", "--level", "zut", "--within", "soon"], "--within takes a time such as 150s"),
        (&["prove", "--level", "zut", "--jobs", "0"], "--jobs takes a whole number from 1 up"),
    ] {
        let bad = cjin(&ting).args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(4), "{args:?}: {bad:?}");
        let stderr = String::from_utf8_lossy(&bad.stderr);
        let last = stderr.lines().last().unwrap();
        assert!(last.contains("tool fault: usage;") && stderr.contains(needle) && last.contains("slower path:"), "{args:?}: {stderr}");
    }
}

#[test]
fn r67_every_verb_explains_itself() {
    let ting = fake_ting();
    let all = cjin(&ting).arg("--help").output().unwrap();
    let text = String::from_utf8_lossy(&all.stdout);
    for part in ["--within <time>", "--jobs <n>", "--include-ignored", "--undeclared", "new-test", "tests-for", "forget", "proven", "show"] {
        assert!(text.contains(part), "cjin --help omits {part}: {text}");
    }
    let nowhere = tempfile::tempdir().unwrap();
    for (verb, part) in [("prove", "--within <time>"), ("prove", "--include-ignored"),("proven", "--zone <name>"), ("tests-for", "<file>"), ("forget", "--because"),
        ("new-test", "--print"), ("init", "--undeclared"), ("show", "findings"), ("show", "<result id>")] {
        let out = cjin(&ting).current_dir(nowhere.path()).args([verb, "--help"]).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{verb} --help: {out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains(part), "{verb} --help: {out:?}");
    }
}

#[test]
fn old_config_needs_migration_but_missing_levels_default_with_a_warning() {
    let ting = fake_ting();
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    for args in [&["init", "-q"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "--allow-empty", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    std::fs::write(top.join("jin.toml"), "[[check]]\nid = \"all\"\nkind = \"command\"\nrun = \"make test\"\n").unwrap();
    let out = cjin(&ting).current_dir(top).args(["prove", "--level", "zut", "--plan"]).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    assert!(said.lines().last().unwrap().contains("tool fault: old-config;"), "{said}");
    for part in ["git mv jin.toml jin1.toml", "[[runner]]\nname = \"rs\"\nkind = \"cargo\"", "Run cjin init", "cjin init --undeclared"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    std::fs::write(top.join("jin.toml"), "[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"tests\"]\n").unwrap();
    for args in [&["prove", "--level", "zut", "--plan", "--zone", "missing"][..], &["proven", "--level", "zit", "--zone", "missing"], &["new-test", "tests/test_a.py", "--level", "rit", "--print"]] {
        let out = cjin(&ting).current_dir(top).args(args).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        if args[0] == "new-test" {
            assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
            assert!(String::from_utf8_lossy(&out.stdout).contains("# codechi:test rit"), "{out:?}");
        } else {
            assert_eq!(out.status.code(), Some(4), "{args:?}: {out:?}");
            assert!(said.lines().last().unwrap().contains("tool fault: usage;"), "{said}");
            assert!(said.contains("missing"), "{said}");
        }
        assert!(said.contains("lists no levels") && said.contains("levels = [\"zut\", \"zit\", \"rit\"]"), "{args:?}: {said}");
    }
}

#[test]
fn tests_for_respects_the_levels() {
    let ting = fake_ting();
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    std::fs::write(top.join("jin.toml"), "[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let run = |args: &[&str]| cjin(&ting).current_dir(top).args(args).output().unwrap();
    let out = run(&["tests-for", "z/a.py"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("levels = [\"zut\", \"zit\", \"rit\"]"), "{out:?}");
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n").unwrap();
    let out = run(&["tests-for", "z/a.py", "--level", "top"]);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("--level takes one of jin.toml's levels"), "{out:?}");
    assert!(said.contains("tool fault: usage; slower path:"), "{out:?}");
}
