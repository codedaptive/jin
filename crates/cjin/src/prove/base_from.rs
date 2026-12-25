use crate::tool_fault::tool_fault;
use cjin_procedure::DefaultBase;

pub(super) fn base_from(first: &dyn Fn(&[&str]) -> Result<String, String>) -> Result<(String, DefaultBase), String> {
    let upstream = match first(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"]) {
        Ok(name) => name,
        Err(error) if cjin_runner::ended_by_stop(&error) => return Err(error),
        Err(error) => {
            return match first(&["rev-parse", "--abbrev-ref", "HEAD"]) {
                Err(stopped) if cjin_runner::ended_by_stop(&stopped) => Err(stopped),
                Ok(head) if head == "HEAD" => fork_point(first),
                _ if error.contains(": fatal: no upstream configured for branch ") => fork_point(first),
                _ => Err(base_error(error, None)),
            }
        }
    };
    first(&["merge-base", "HEAD", "@{upstream}"])
        .map(|base| (base, DefaultBase::None))
        .map_err(|error| base_error(error, Some(&upstream)))
}

fn fork_point(first: &dyn Fn(&[&str]) -> Result<String, String>) -> Result<(String, DefaultBase), String> {
    let optional = |args: &[&str]| match first(args) {
        Ok(answer) => Ok(Some(answer)),
        Err(error) if error.trim_end() == format!("git {}:", args.join(" ")) => Ok(None),
        Err(error) => Err(base_error(error, None)),
    };
    for branch in ["refs/heads/develop", "refs/remotes/origin/develop"] {
        if optional(&["rev-parse", "--verify", "-q", branch])?.is_none() {
            continue;
        }
        if let Some(base) = optional(&["merge-base", "HEAD", branch])? {
            return Ok((base, DefaultBase::ForkPoint));
        }
    }
    Ok(("HEAD".into(), DefaultBase::Head))
}

fn base_error(error: String, upstream: Option<&str>) -> String {
    if cjin_runner::ended_by_stop(&error) {
        return error;
    }
    match upstream {
        Some(name) if error.trim_end() == "git merge-base HEAD @{upstream}:" => tool_fault(
            "git", "the same command with --base <revision>",
            &format!("{error}HEAD's upstream is {name}, but git finds no merge-base with it. Fetch the history that joins them or give --base <revision>."),
        ),
        _ => tool_fault("git", "the same command once git answers", &error),
    }
}
