use std::path::Path;

pub(super) fn git_out(top: &Path, args: &[&str]) -> String {
    let out = scratch_procs::git(top)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}
