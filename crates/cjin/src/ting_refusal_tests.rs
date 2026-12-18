// codechi:test zut
use super::ting_refusal::ting_refusal;
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::path::Path;

#[test]
fn ting_refusal_classifies_ting_errors() {
    let cases = [
        (
            "building", TingError::NotReady(NotReady::NotYet(NotYetWhy::Building)),
            "4:Ting is not ready for /r: Ting is still building its index: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "queued", TingError::NotReady(NotReady::NotYet(NotYetWhy::Queued(3))),
            "4:Ting is not ready for /r: Ting has the index queued at place 3: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "not yet silent", TingError::NotReady(NotReady::NotYet(NotYetWhy::Silent)),
            "4:Ting is not ready for /r: Ting did not answer: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "silent", TingError::NotReady(NotReady::Silent(30)),
            "4:Ting is not ready for /r: Ting did not answer within 30 s: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "incomplete", TingError::NotReady(NotReady::Incomplete("missing src".into())),
            "4:Ting is not ready for /r: Ting's index is incomplete: missing src: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "stale", TingError::NotReady(NotReady::Stale("lib.rs".into())),
            "4:Ting is not ready for /r: Ting's index is stale: lib.rs: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "failed", TingError::NotReady(NotReady::Failed("boom".into())),
            "4:Ting is not ready for /r: Ting failed: boom: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "cut short", TingError::NotReady(NotReady::CutShort("limit".into())),
            "4:Ting is not ready for /r: Ting cut its answer short: limit: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "plain text", TingError::NotReady(NotReady::PlainText("busy".into())),
            "4:Ting is not ready for /r: Ting answered plain text where JSON was asked: busy: cannot run yet. Run the same command again once Ting is ready.",
        ),
        (
            "missing", TingError::NotReady(NotReady::Missing),
            "3:Ting is not installed: put ccting on PATH or set CJIN_CCTING to its path.",
        ),
        (
            "no index", TingError::NotReady(NotReady::NoIndex),
            "3:Ting has no index of this folder: run ccting init.",
        ),
        (
            "too old", TingError::NotReady(NotReady::TooOld("0.9".into())),
            "3:Ting 0.9 is too old: Jin needs Ting 1.0.1 or later. Install Ting 1.0.1 or later, or set CJIN_CCTING to its path.",
        ),
        ("other", TingError::Other("boom".into()), "4:Ting failed: boom"),
    ];
    for (name, error, expected) in cases {
        assert_eq!(ting_refusal(Path::new("/r"), error), expected, "case: {name}");
    }
}
