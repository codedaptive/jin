use cjin_cases::ToolFault;

pub(super) fn base_from(first: &dyn Fn(&[&str]) -> Result<String, String>) -> Result<String, String> {
    let upstream = match first(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"]) {
        Ok(name) => name,
        Err(error) if cjin_runner::ended_by_stop(&error) => return Err(error),
        Err(error) => {
            return match first(&["rev-parse", "--abbrev-ref", "HEAD"]) {
                Ok(head) if head == "HEAD" => Ok("HEAD".into()),
                Err(stopped) if cjin_runner::ended_by_stop(&stopped) => Err(stopped),
                _ => base_error(error, None),
            }
        }
    };
    first(&["merge-base", "HEAD", "@{upstream}"]).or_else(|error| base_error(error, Some(&upstream)))
}

fn base_error(error: String, upstream: Option<&str>) -> Result<String, String> {
    if cjin_runner::ended_by_stop(&error) {
        return Err(error);
    }
    let (cause, slower_path) = match upstream {
        None if error.contains(": fatal: no upstream configured for branch ") => return Ok("HEAD".into()),
        Some(name) if error.trim_end() == "git merge-base HEAD @{upstream}:" => (
            format!("{error}HEAD's upstream is {name}, but git finds no merge-base with it. Fetch the history that joins them or give --base <revision>."),
            "the same command with --base <revision>",
        ),
        _ => (error, "the same command once git answers"),
    };
    let mut fault = ToolFault::new("git", slower_path);
    fault.commands.push(match upstream {
        Some(_) => "git merge-base HEAD @{upstream}".into(),
        None => "git rev-parse --abbrev-ref --symbolic-full-name @{upstream}".into(),
    });
    Err(fault.error(&cause))
}
