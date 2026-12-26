use super::base_from::base_from;
use cjin_procedure::DefaultBase;
use cjin_runner::{RunFault, StopKind::{Bound, Ended}};

enum Want {
    Base(&'static str, DefaultBase),
    Stop(RunFault),
    Fault(&'static str, &'static str),
}

#[test]
fn base_from_takes_upstream_then_fork_point_from_develop_then_head() {
    let stop = RunFault::Stopped(Ended, "git rev-parse interrupted".into());
    let cut = RunFault::Stopped(Bound, "cut".into());
    let failed = |text: &str| Err(RunFault::Failed(text.to_owned()));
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
    const UNASKED: Result<&str, RunFault> = Err(RunFault::Failed(String::new()));
    let rows = [
        ("detached, neither ref", failed(detached), Ok("HEAD"), UNASKED, failed(no_local), UNASKED, failed(no_remote), UNASKED, Want::Base("HEAD", DefaultBase::Head)),
        ("no upstream, neither ref", failed(unset), Ok("main"), UNASKED, failed(no_local), UNASKED, failed(no_remote), UNASKED, Want::Base("HEAD", DefaultBase::Head)),
        ("upstream", Ok("origin/main"), UNASKED, Ok("abc123"), UNASKED, UNASKED, UNASKED, UNASKED, Want::Base("abc123", DefaultBase::None)),
        ("head question fails", failed(detached), failed("git rev-parse --abbrev-ref HEAD: failed"), UNASKED, UNASKED, UNASKED, UNASKED, UNASKED, Want::Fault(detached, git)),
        ("head question stops", failed(detached), Err(stop.clone()), UNASKED, UNASKED, UNASKED, UNASKED, UNASKED, Want::Stop(stop.clone())),
        ("upstream question fails", failed("git rev-parse: failed"), Ok("main"), UNASKED, UNASKED, UNASKED, UNASKED, UNASKED, Want::Fault("git rev-parse: failed", git)),
        ("upstream question stops", Err(stop.clone()), UNASKED, UNASKED, UNASKED, UNASKED, UNASKED, UNASKED, Want::Stop(stop.clone())),
        ("bound on first call", Err(cut.clone()), UNASKED, UNASKED, UNASKED, UNASKED, UNASKED, UNASKED, Want::Stop(RunFault::Stopped(Bound, "cut".into()))),
        ("bound on merge-base", Ok("origin/main"), UNASKED, Err(cut), UNASKED, UNASKED, UNASKED, UNASKED, Want::Stop(RunFault::Stopped(Bound, "cut".into()))),
        ("upstream unrelated", Ok("origin/main"), UNASKED, failed(no_upstream_base), UNASKED, UNASKED, UNASKED, UNASKED, Want::Fault(no_upstream_base, "tool fault: git; slower path: the same command with --base <revision>")),
        ("local fork point", failed(unset), Ok("main"), UNASKED, Ok("develop-id"), Ok("f0rk01"), UNASKED, UNASKED, Want::Base("f0rk01", DefaultBase::ForkPoint)),
        ("remote fork point", failed(unset), Ok("main"), UNASKED, failed(no_local), UNASKED, Ok("remote-id"), Ok("f0rk02"), Want::Base("f0rk02", DefaultBase::ForkPoint)),
        ("unrelated local, remote fork point", failed(unset), Ok("main"), UNASKED, Ok("develop-id"), failed(unrelated), Ok("remote-id"), Ok("f0rk03"), Want::Base("f0rk03", DefaultBase::ForkPoint)),
        ("unrelated local, no remote", failed(unset), Ok("main"), UNASKED, Ok("develop-id"), failed(unrelated), failed(no_remote), UNASKED, Want::Base("HEAD", DefaultBase::Head)),
        ("detached local fork point", failed(detached), Ok("HEAD"), UNASKED, Ok("develop-id"), Ok("f0rk04"), UNASKED, UNASKED, Want::Base("f0rk04", DefaultBase::ForkPoint)),
        ("both unrelated", failed(unset), Ok("main"), UNASKED, Ok("develop-id"), failed(unrelated), Ok("remote-id"), failed(unrelated_remote), Want::Base("HEAD", DefaultBase::Head)),
        ("local verify stops", failed(unset), Ok("main"), UNASKED, Err(stop.clone()), UNASKED, UNASKED, UNASKED, Want::Stop(stop.clone())),
        ("local merge stops", failed(unset), Ok("main"), UNASKED, Ok("develop-id"), Err(stop.clone()), UNASKED, UNASKED, Want::Stop(stop.clone())),
        ("remote verify stops", failed(unset), Ok("main"), UNASKED, failed(no_local), UNASKED, Err(stop.clone()), UNASKED, Want::Stop(stop.clone())),
        ("remote merge stops", failed(unset), Ok("main"), UNASKED, failed(no_local), UNASKED, Ok("remote-id"), Err(stop.clone()), Want::Stop(stop.clone())),
        ("bound looks like missing ref", failed(unset), Ok("main"), UNASKED, Err(RunFault::Stopped(Bound, no_local.into())), UNASKED, UNASKED, UNASKED, Want::Stop(RunFault::Stopped(Bound, no_local.into()))),
        ("local verify faults", failed(unset), Ok("main"), UNASKED, failed(bad_verify_local), UNASKED, UNASKED, UNASKED, Want::Fault(bad_verify_local, git)),
        ("local merge faults", failed(unset), Ok("main"), UNASKED, Ok("develop-id"), failed(bad_local), UNASKED, UNASKED, Want::Fault(bad_local, git)),
        ("remote verify faults", failed(unset), Ok("main"), UNASKED, failed(no_local), UNASKED, failed(bad_verify_remote), UNASKED, Want::Fault(bad_verify_remote, git)),
        ("remote merge faults", failed(unset), Ok("main"), UNASKED, failed(no_local), UNASKED, Ok("remote-id"), failed(bad_remote), Want::Fault(bad_remote, git)),
    ];
    let mut failures = Vec::new();
    for (name, upstream, head, merge_upstream, verify_local, merge_local, verify_remote, merge_remote, want) in rows {
        let answer = base_from(&|args: &[&str]| {
            let said = match args {
                ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"] => &upstream,
                ["rev-parse", "--abbrev-ref", "HEAD"] => &head,
                ["merge-base", "HEAD", "@{upstream}"] => &merge_upstream,
                ["rev-parse", "--verify", "-q", "refs/heads/develop"] => &verify_local,
                ["merge-base", "HEAD", "refs/heads/develop"] => &merge_local,
                ["rev-parse", "--verify", "-q", "refs/remotes/origin/develop"] => &verify_remote,
                ["merge-base", "HEAD", "refs/remotes/origin/develop"] => &merge_remote,
                _ => &UNASKED,
            };
            assert_ne!(said, &UNASKED, "{name}: unexpected git call {args:?}");
            said.clone().map(str::to_owned)
        });
        let matches = match want {
            Want::Base(base, kind) => answer.as_ref().is_ok_and(|said| said.0 == base && said.1 == kind),
            Want::Stop(expected) => answer.as_ref() == Err(&expected),
            Want::Fault(cause, fault) => matches!(&answer, Err(RunFault::Failed(said)) if said.contains(cause) && said.ends_with(fault)),
        };
        if !matches {
            failures.push(format!("{name}: {answer:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
