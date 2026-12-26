// codechi:test zut
use super::commit_answer;
use cjin_repo::CommitAnswer;
use cjin_runner::RunFault;

#[test]
fn commit_answer_maps_gits_exit() {
    let what = "git rev-parse --verify --quiet --end-of-options x^{commit}";
    for (code, stdout, stderr, expected) in [
        (
            Some(0),
            "0123456789abcdef0123456789abcdef01234567\n",
            "",
            CommitAnswer::Commit("0123456789abcdef0123456789abcdef01234567".to_owned()),
        ),
        (Some(1), "", "", CommitAnswer::NoCommit),
        (
            Some(128),
            "",
            "fatal: not a git repository (or any of the parent directories): .git\n",
            CommitAnswer::Fault(RunFault::Failed("git rev-parse --verify --quiet --end-of-options x^{commit}: fatal: not a git repository (or any of the parent directories): .git".to_owned())),
        ),
        (
            None,
            "",
            "killed",
            CommitAnswer::Fault(RunFault::Failed("git rev-parse --verify --quiet --end-of-options x^{commit}: killed".to_owned())),
        ),
    ] {
        assert_eq!(commit_answer(what, code, stdout.as_bytes(), stderr.as_bytes()), expected, "{code:?}");
    }
}
