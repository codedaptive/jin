use super::base_from::base_from;
use cjin_procedure::DefaultBase;

enum Want {
    Base(&'static str, DefaultBase),
    Stop,
    Fault(&'static str, &'static str),
}

#[test]
fn base_from_takes_upstream_then_fork_point_from_develop_then_head() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let detached = "git rev-parse --abbrev-ref --symbolic-full-name @{upstream}: fatal: HEAD does not point to a branch";
    let unset = "git rev-parse --abbrev-ref --symbolic-full-name @{upstream}: fatal: no upstream configured for branch 'main'";
    let git = "tool fault: git; slower path: the same command once git answers";
    let no_upstream_base = "git merge-base HEAD @{upstream}: ";
    let no_local = "git rev-parse --verify -q refs/heads/develop: ";
    let no_remote = "git rev-parse --verify -q refs/remotes/origin/develop: ";
    let unrelated = "git merge-base HEAD refs/heads/develop: ";
    let unrelated_remote = "git merge-base HEAD refs/remotes/origin/develop: ";
    let bad_local = "git merge-base HEAD refs/heads/develop: fatal: bad object";
    let bad_remote = "git merge-base HEAD refs/remotes/origin/develop: fatal: bad object";
    let bad_verify_local = "git rev-parse --verify -q refs/heads/develop: fatal: bad object";
    let bad_verify_remote = "git rev-parse --verify -q refs/remotes/origin/develop: fatal: bad object";
    let unasked = Err("unasked");
    let rows = [
        ("detached, neither ref", Err(detached), Ok("HEAD"), unasked, Err(no_local), unasked, Err(no_remote), unasked, Want::Base("HEAD", DefaultBase::Head)),
        ("no upstream, neither ref", Err(unset), Ok("main"), unasked, Err(no_local), unasked, Err(no_remote), unasked, Want::Base("HEAD", DefaultBase::Head)),
        ("upstream", Ok("origin/main"), unasked, Ok("abc123"), unasked, unasked, unasked, unasked, Want::Base("abc123", DefaultBase::None)),
        ("head question fails", Err(detached), Err("git rev-parse --abbrev-ref HEAD: failed"), unasked, unasked, unasked, unasked, unasked, Want::Fault(detached, git)),
        ("head question stops", Err(detached), Err(stop.as_str()), unasked, unasked, unasked, unasked, unasked, Want::Stop),
        ("upstream question fails", Err("git rev-parse: failed"), Ok("main"), unasked, unasked, unasked, unasked, unasked, Want::Fault("git rev-parse: failed", git)),
        ("upstream question stops", Err(stop.as_str()), unasked, unasked, unasked, unasked, unasked, unasked, Want::Stop),
        ("upstream unrelated", Ok("origin/main"), unasked, Err(no_upstream_base), unasked, unasked, unasked, unasked, Want::Fault(no_upstream_base, "tool fault: git; slower path: the same command with --base <revision>")),
        ("local fork point", Err(unset), Ok("main"), unasked, Ok("develop-id"), Ok("f0rk01"), unasked, unasked, Want::Base("f0rk01", DefaultBase::ForkPoint)),
        ("remote fork point", Err(unset), Ok("main"), unasked, Err(no_local), unasked, Ok("remote-id"), Ok("f0rk02"), Want::Base("f0rk02", DefaultBase::ForkPoint)),
        ("unrelated local, remote fork point", Err(unset), Ok("main"), unasked, Ok("develop-id"), Err(unrelated), Ok("remote-id"), Ok("f0rk03"), Want::Base("f0rk03", DefaultBase::ForkPoint)),
        ("unrelated local, no remote", Err(unset), Ok("main"), unasked, Ok("develop-id"), Err(unrelated), Err(no_remote), unasked, Want::Base("HEAD", DefaultBase::Head)),
        ("detached local fork point", Err(detached), Ok("HEAD"), unasked, Ok("develop-id"), Ok("f0rk04"), unasked, unasked, Want::Base("f0rk04", DefaultBase::ForkPoint)),
        ("both unrelated", Err(unset), Ok("main"), unasked, Ok("develop-id"), Err(unrelated), Ok("remote-id"), Err(unrelated_remote), Want::Base("HEAD", DefaultBase::Head)),
        ("local verify stops", Err(unset), Ok("main"), unasked, Err(stop.as_str()), unasked, unasked, unasked, Want::Stop),
        ("local merge stops", Err(unset), Ok("main"), unasked, Ok("develop-id"), Err(stop.as_str()), unasked, unasked, Want::Stop),
        ("remote verify stops", Err(unset), Ok("main"), unasked, Err(no_local), unasked, Err(stop.as_str()), unasked, Want::Stop),
        ("remote merge stops", Err(unset), Ok("main"), unasked, Err(no_local), unasked, Ok("remote-id"), Err(stop.as_str()), Want::Stop),
        ("local verify faults", Err(unset), Ok("main"), unasked, Err(bad_verify_local), unasked, unasked, unasked, Want::Fault(bad_verify_local, git)),
        ("local merge faults", Err(unset), Ok("main"), unasked, Ok("develop-id"), Err(bad_local), unasked, unasked, Want::Fault(bad_local, git)),
        ("remote verify faults", Err(unset), Ok("main"), unasked, Err(no_local), unasked, Err(bad_verify_remote), unasked, Want::Fault(bad_verify_remote, git)),
        ("remote merge faults", Err(unset), Ok("main"), unasked, Err(no_local), unasked, Ok("remote-id"), Err(bad_remote), Want::Fault(bad_remote, git)),
    ];
    let mut failures = Vec::new();
    for (name, upstream, head, merge_upstream, verify_local, merge_local, verify_remote, merge_remote, want) in rows {
        let answer = base_from(&|args: &[&str]| {
            let said = match args {
                ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"] => upstream,
                ["rev-parse", "--abbrev-ref", "HEAD"] => head,
                ["merge-base", "HEAD", "@{upstream}"] => merge_upstream,
                ["rev-parse", "--verify", "-q", "refs/heads/develop"] => verify_local,
                ["merge-base", "HEAD", "refs/heads/develop"] => merge_local,
                ["rev-parse", "--verify", "-q", "refs/remotes/origin/develop"] => verify_remote,
                ["merge-base", "HEAD", "refs/remotes/origin/develop"] => merge_remote,
                _ => unasked,
            };
            said.map(str::to_string).map_err(str::to_string)
        });
        let matches = match want {
            Want::Base(base, kind) => answer.as_ref().is_ok_and(|said| said.0 == base && said.1 == kind),
            Want::Stop => answer.as_ref() == Err(&stop),
            Want::Fault(cause, fault) => answer.as_ref().is_err_and(|said| said.contains(cause) && said.ends_with(fault)),
        };
        if !matches {
            failures.push(format!("{name}: {answer:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
