// codechi:test zut
use super::ting_refusal::ting_refusal;
use cjin_ting::{NotYetWhy, TingError};

#[test]
fn ting_refusal_classifies_ting_errors() {
    let cases = [
        (
            "building",
            TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Building },
            "4:Ting is still building its index of /r: cannot run yet. Run the same command again once Ting is done.\ntool fault: ting-not-ready; slower path: the same command once Ting is ready, or a jin.toml written by hand",
        ),
        (
            "queued",
            TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Queued(3) },
            "4:Ting has the index of /r queued at place 3: cannot run yet. Run the same command again once Ting is done.\ntool fault: ting-not-ready; slower path: the same command once Ting is ready, or a jin.toml written by hand",
        ),
        (
            "silent",
            TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent },
            "4:Ting did not answer within 30 s about /r: cannot run yet. Run the same command again once Ting answers.\ntool fault: ting-not-ready; slower path: the same command once Ting is ready, or a jin.toml written by hand",
        ),
        (
            "bound",
            TingError::Other("ccting checkpoint was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into()),
            "4:the bound passed before the first test could be launched; 0 test runs started. ccting checkpoint was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.\ntool fault: no-progress; slower path: a longer --within, or none",
        ),
        (
            "told to stop",
            TingError::Other("ccting checkpoint --json was ended because Jin was told to stop, with every process it started; nothing it printed was kept.".into()),
            "ccting checkpoint --json was ended because Jin was told to stop, with every process it started; nothing it printed was kept.",
        ),
        (
            "other",
            TingError::Other("boom".into()),
            "4:Ting failed: boom\ntool fault: no-ting; slower path: ccting sync <top>, then the same command, or a jin.toml written by hand",
        ),
        (
            "too old",
            TingError::TooOld("0.9".into()),
            "4:Ting 0.9 cannot list test files and levels; ccting tests needs Ting 1.0.1 or later. Install Ting 1.0.1 or later, or set CJIN_CCTING to its path.\ntool fault: no-ting; slower path: ccting sync <top>, then the same command, or a jin.toml written by hand",
        ),
    ];
    for (name, error, expected) in cases {
        assert_eq!(ting_refusal(error), expected, "case: {name}");
    }
}
