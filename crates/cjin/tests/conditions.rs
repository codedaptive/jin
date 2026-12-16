// codechi:test rit
use std::process::Command;

/// Use the release under acceptance when supplied. Cargo may replace its debug executable during a proof.
fn cjin() -> Command {
    Command::new(std::env::var_os("CJIN_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_cjin").into()))
}

#[test]
fn version_and_help_identify_the_cargo_release() {
    for flag in ["--version", "--help"] {
        let output = cjin().arg(flag).output().unwrap();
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
    let bad = cjin().args(["prove", "--level"]).output().unwrap();
    assert_eq!(bad.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("--level needs a level"));
}

#[test]
fn base_without_a_revision_is_refused_and_runs_nothing() {
    for args in [&["prove", "--base"][..], &["prove", "--base", "--plan"]] {
        let bad = cjin().args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(3), "{args:?}");
        assert!(String::from_utf8_lossy(&bad.stderr).contains("--base needs a revision"), "{args:?}");
    }
}

#[test]
fn prove_needs_a_level_and_full_needs_a_reason() {
    for (args, needle) in [
        (&["prove"][..], "prove needs --level <word>"),
        (&["prove", "--plan"], "prove needs --level <word>"),
        (&["prove", "--level", "zut", "--full"], "--full needs --because"),
        (&["prove", "--level", "zut", "--because", "why"], "--full needs --because"),
        (&["prove", "--level", "zut", "--zone"], "--zone needs a zone"),
    ] {
        let bad = cjin().args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(3), "{args:?}");
        assert!(String::from_utf8_lossy(&bad.stderr).contains(needle), "{args:?}: {bad:?}");
    }
}

#[test]
fn proven_needs_a_level_and_show_takes_no_flag() {
    let proven = cjin().args(["proven"]).output().unwrap();
    assert_eq!(proven.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&proven.stderr).contains("proven needs --level <word>"), "{proven:?}");
    let show = cjin().args(["show", "--gaps"]).output().unwrap();
    assert_eq!(show.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&show.stderr).contains("show does not take --gaps"), "{show:?}");
}

#[test]
fn within_and_jobs_need_a_value_they_can_use() {
    for (args, needle) in [
        (&["prove", "--level", "zut", "--within"][..], "--within needs a time"),
        (&["prove", "--level", "zut", "--within", "soon"], "--within takes a time such as 150s"),
        (&["prove", "--level", "zut", "--jobs", "0"], "--jobs takes a whole number from 1 up"),
    ] {
        let bad = cjin().args(args).output().unwrap();
        assert_eq!(bad.status.code(), Some(3), "{args:?}");
        assert!(String::from_utf8_lossy(&bad.stderr).contains(needle), "{args:?}: {bad:?}");
    }
}
