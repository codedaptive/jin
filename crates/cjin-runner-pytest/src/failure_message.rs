use crate::failed::Failed;
use cjin_runner::Uncollected;

pub(crate) fn failure_message(
    root: &str, why: &str, output: &str, reports: Result<Vec<Uncollected>, Failed>,
    session: &Result<(), String>, allow_uncollected: bool,
) -> Result<Vec<Uncollected>, String> {
    match (reports, session) {
        (Err(Failed::Exit), _) => {
            let tail: Vec<_> = output.lines().rev().take(20).collect();
            Err(format!("Listing {root} failed ({why}):\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
        }
        (Err(Failed::Incomplete), _) => Err(format!("incomplete pytest listing for {root}.")),
        (Ok(_), Err(message)) => Err(message.clone()),
        (Ok(files), Ok(())) if allow_uncollected || files.is_empty() => Ok(files),
        (Ok(files), Ok(())) => Err(files.into_iter().map(|file| {
            format!("Listing {root}: pytest could not collect {}:\n{}", file.path, file.output)
        }).collect::<Vec<_>>().join("\n")),
    }
}

#[cfg(test)]
#[path = "failure_message_tests.rs"]
mod tests;
