// codechi:test zut
use super::found::found;
use cjin_repo::CommitAnswer::{Commit, Fault, NoCommit};
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::Bound};

#[test]
fn found_maps_the_answer_to_a_commit_or_its_fault() {
    for (answer, rev, given, expected) in [
        (Commit("0123456789abcdef0123456789abcdef01234567".into()), "main", true, Ok("0123456789abcdef0123456789abcdef01234567".into())),
        (Fault(Failed("raw".into())), "main", true, Err(Failed("raw".into()))),
        (Fault(Stopped(Bound, "stopped".into())), "HEAD", false, Err(Stopped(Bound, "stopped".into()))),
        (
            NoCommit, "nosuchrev", true,
            Err(Failed("4:--base nosuchrev names no commit.\ntool fault: usage; slower path: cjin prove --help, or the same command with a revision git resolves".into())),
        ),
        (
            NoCommit, "HEAD", false,
            Err(Failed("4:git rev-parse --verify --quiet --end-of-options HEAD^{commit}: HEAD names no commit\ntool fault: git; slower path: the same command once git answers".into())),
        ),
    ] {
        assert_eq!(found(answer, rev, given), expected, "rev={rev}, given={given}");
    }
}
