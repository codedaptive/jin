use super::{dispatch, help_text};
use crate::args::{ChecksArgs, Command, ProvenArgs, RunArgs, StatusArgs};
use crate::seam::Unwired;
use std::path::Path;

#[test]
fn help_prints_the_help_and_exits_0() {
    let a = dispatch(&Command::Help, &Unwired, Path::new("/r"));
    assert_eq!((a.stdout.as_str(), a.code), (help_text(), 0));
}

#[test]
fn version_is_one_line_naming_tn() {
    let a = dispatch(&Command::Version, &Unwired, Path::new("/r"));
    assert_eq!(a.code, 0);
    assert_eq!(a.stdout, format!("tn {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn each_verb_reaches_its_own_seam_method() {
    let cases = [
        (Command::Run(RunArgs::default()), "tn: run cannot finish: this build of tn has no runners API"),
        (Command::Status(StatusArgs::default()), "tn: status cannot finish: this build of tn has no receipts API"),
        (
            Command::Proven(ProvenArgs { commit: "HEAD".into(), ..Default::default() }),
            "tn: proven cannot finish: this build of tn has no receipts API to read proof at a commit",
        ),
        (Command::Checks(ChecksArgs::default()), "tn: checks cannot finish: this build of tn has no checks API"),
    ];
    for (cmd, start) in cases {
        let a = dispatch(&cmd, &Unwired, Path::new("/r"));
        assert_eq!(a.code, 3);
        assert!(a.stdout.starts_with(start), "{cmd:?}: {}", a.stdout);
    }
}
