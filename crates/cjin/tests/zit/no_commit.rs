// codechi:test zit
use crate::git_out::git_out;
use crate::ready_ting::ready_ting;
use crate::scratch_ting::ScratchTing;

#[test]
fn proven_without_a_head_commit_does_not_open_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    ready_ting(&ting);
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[zone]]\nname = \"alpha\"\npaths = [\"alpha\"]\n").unwrap();
    std::fs::create_dir(top.join("alpha")).unwrap();
    git_out(top, &["init", "-q", "-b", "main"]);
    let out = ting.cjin().current_dir(top).args(["proven", "--level", "rit"]).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(1), "{stdout}\n{stderr}");
    for line in [
        "not proven: zone:alpha zut has no receipt for its code. prove --level zut proves it.",
        "not proven: zone:alpha zit has no receipt for its code. prove --level zit proves it.",
        "not proven: repo rit has no receipt for its code. prove --level rit proves it.",
    ] {
        assert_eq!(stdout.matches(line).count(), 1, "{line}: {stdout}\n{stderr}");
    }
    assert_eq!(std::fs::read_dir(ting.jin_state()).unwrap().count(), 0);
}

#[test]
fn forget_without_a_head_commit_has_nothing_to_forget() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    ready_ting(&ting);
    std::fs::write(top.join("jin.toml"), "levels = [\"zut\", \"zit\", \"rit\"]\n").unwrap();
    git_out(top, &["init", "-q", "-b", "main"]);
    let out = ting.cjin().current_dir(top).args(["forget", "example", "--because", "reason"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "example has no result on this tree; nothing to forget.\n");
    assert_eq!(std::fs::read_dir(ting.jin_state()).unwrap().count(), 0);
}

#[test]
fn init_without_a_head_commit_is_no_commit() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    ready_ting(&ting);
    std::fs::write(top.join("pyproject.toml"), "[project]\nname = \"example\"\nversion = \"0.1.0\"\n").unwrap();
    git_out(top, &["init", "-q", "-b", "main"]);
    let out = ting.cjin().current_dir(top).arg("init").output().unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(4), "{stderr}");
    assert_eq!(stderr.lines().last(), Some("cjin: tool fault: no-commit; slower path: the repository's first commit, then the same command"), "{stderr}");
    assert!(!top.join("jin.toml").exists());
    assert_eq!(std::fs::read_dir(ting.jin_state()).unwrap().count(), 0);
}
