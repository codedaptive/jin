use super::base_from::base_from;

enum Want {
    Base(&'static str),
    Stop,
    Fault(&'static str, &'static str),
}

#[test]
fn base_from_takes_head_only_where_there_is_no_upstream() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let detached = "git rev-parse --abbrev-ref --symbolic-full-name @{upstream}: fatal: HEAD does not point to a branch";
    let unset = "git rev-parse --abbrev-ref --symbolic-full-name @{upstream}: fatal: no upstream configured for branch 'main'";
    let git = "tool fault: git; slower path: the same command once git answers";
    let no_merge_base = "git merge-base HEAD @{upstream}: ";
    let rows: [(Result<&str, &str>, Result<&str, &str>, Result<&str, &str>, Want); 8] = [
        (Err(detached), Ok("HEAD"), Err("unasked"), Want::Base("HEAD")),
        (Err(unset), Ok("main"), Err("unasked"), Want::Base("HEAD")),
        (Ok("origin/main"), Ok("main"), Ok("abc123"), Want::Base("abc123")),
        (Err(detached), Err("git rev-parse --abbrev-ref HEAD: failed"), Err("unasked"), Want::Fault(detached, git)),
        (Err(detached), Err(stop.as_str()), Err("unasked"), Want::Stop),
        (Err("git rev-parse: failed"), Ok("main"), Err("unasked"), Want::Fault("git rev-parse: failed",
            "command: git rev-parse --abbrev-ref --symbolic-full-name @{upstream}\ntool fault: git; slower path: the same command once git answers")),
        (Err(stop.as_str()), Ok("HEAD"), Err("unasked"), Want::Stop),
        (Ok("origin/main"), Ok("main"), Err(no_merge_base),
            Want::Fault(no_merge_base, "command: git merge-base HEAD @{upstream}\ntool fault: git; slower path: the same command with --base <revision>")),
    ];
    for (upstream, head, merge_base, want) in rows {
        let answer = base_from(&|args: &[&str]| {
            let said: Result<&str, &str> = match args {
                ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"] => upstream,
                ["rev-parse", "--abbrev-ref", "HEAD"] => head,
                ["merge-base", "HEAD", "@{upstream}"] => merge_base,
                _ => Err("unasked"),
            };
            said.map(str::to_string).map_err(str::to_string)
        });
        match want {
            Want::Base(base) => assert_eq!(answer.as_deref(), Ok(base), "{upstream:?} {head:?}"),
            Want::Stop => assert_eq!(answer, Err(stop.clone()), "{upstream:?} {head:?}"),
            Want::Fault(cause, fault) => {
                let said = answer.as_ref().unwrap_err();
                assert!(said.contains(cause) && said.ends_with(fault), "{upstream:?} {head:?}: {said}");
            }
        }
    }
}
