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
