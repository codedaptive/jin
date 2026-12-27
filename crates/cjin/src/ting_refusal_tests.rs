// codechi:test zut
use super::ting_refusal::ting_refusal;
use cjin_runner::{RunFault, StopKind};
use cjin_ting::StopKind::{Bound, Told};
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::path::Path;

#[test]
fn ting_refusal_classifies_ting_errors() {
    let missing = "4:Ting cannot answer for /r: Ting is not installed: put ccting on PATH or set CJIN_CCTING to its path. Nothing was written.\n\
        tool fault: no-ting; slower path: put ccting on PATH or set CJIN_CCTING to its path, then cjin init; or a jin.toml written by hand";
    let no_index = "4:Ting cannot answer for /r: Ting has no index of this folder: run ccting init. Nothing was written.\n\
        tool fault: no-ting; slower path: ccting init /r, then cjin init; or a jin.toml written by hand";
    let old = "4:Ting cannot answer for /r: Ting 0.9 is too old: Jin needs Ting 1.0.1 or later. Nothing was written.\n\
        tool fault: no-ting; slower path: install Ting 1.0.1 or later, then cjin init; or a jin.toml written by hand";
    let silent = "4:Ting is not ready for /r: Ting did not answer within 30 s. Nothing was written.\n\
        tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand";
    let cases = [
        (TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Building },
         "4:Ting is not ready for /r: Ting is still building its index. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Queued(3) },
         "4:Ting is not ready for /r: Ting has the index queued at place 3. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent(30) }, silent),
        (TingError::NotReady(NotReady::NotYet(NotYetWhy::Silent(30))),
         "4:Ting is not ready for /r: Ting did not answer within 30 s. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::Silent(60)),
         "4:Ting is not ready for /r: Ting did not answer within 60 s. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::Incomplete("src".into())),
         "4:Ting is not ready for /r: Ting's index is incomplete: src. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::Stale("src".into())),
         "4:Ting is not ready for /r: Ting's index is stale: src. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::Failed("sync".into())),
         "4:Ting is not ready for /r: Ting failed: sync. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::CutShort("limit".into())),
         "4:Ting is not ready for /r: Ting cut its answer short: limit. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotReady(NotReady::PlainText("oops".into())),
         "4:Ting is not ready for /r: Ting answered plain text where JSON was asked: oops. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::Other("boom".into()),
         "4:Ting is not ready for /r: Ting failed: boom. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
        (TingError::NotFound, missing),
        (TingError::NoIndex("/r".into()), no_index),
        (TingError::TooOld("0.9".into()), old),
        (TingError::NotReady(NotReady::Missing), missing),
        (TingError::NotReady(NotReady::NoIndex), no_index),
        (TingError::NotReady(NotReady::TooOld("0.9".into())), old),
        (TingError::NotReady(NotReady::NotAsked),
         "4:Ting is not ready for /r: the Ting wait ended before Jin could ask again. Nothing was written.\n\
          tool fault: ting-not-ready; slower path: cjin init once Ting is ready, or a jin.toml written by hand"),
    ].map(|(error, text)| (error, RunFault::Failed(text.into())));
    let stops = [
        (TingError::NotReady(NotReady::Stopped(Told, "t".into(), None)), RunFault::Stopped(StopKind::Ended, "t".into())),
        (TingError::Stopped(Told, "t".into()), RunFault::Stopped(StopKind::Ended, "t".into())),
        (TingError::NotReady(NotReady::Stopped(Bound, "t".into(), Some("pendingChanges 12".into()))), RunFault::Stopped(StopKind::Bound, "t".into())),
        (TingError::Stopped(Bound, "t".into()), RunFault::Stopped(StopKind::Bound, "t".into())),
    ];
    for (index, (error, expected)) in cases.into_iter().chain(stops).enumerate() {
        assert_eq!(ting_refusal(Path::new("/r"), "cjin init", error), expected, "row {index}");
    }
}
