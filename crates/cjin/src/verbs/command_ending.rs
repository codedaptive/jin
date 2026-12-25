use crate::fault_ending::fault_ending;
use crate::repeat_said::repeat_said;

pub(super) fn command_ending(exit: i32, message: &str, stop: Option<String>, held: Option<String>) -> String {
    match (exit, stop) {
        (1, stop) => held.into_iter()
            .chain(stop)
            .chain([format!("cjin: {message}")])
            .collect::<Vec<_>>()
            .join("\n"),
        (5, stop) => held.into_iter()
            .chain([format!("cjin: {message}")])
            .chain(stop.map(|line| repeat_said(&line)))
            .collect::<Vec<_>>()
            .join("\n"),
        (_, Some(line)) => fault_ending(held, &format!("{line}\n{message}")),
        (_, None) => fault_ending(held, message),
    }
}

#[cfg(test)]
#[path = "command_ending_tests.rs"]
mod tests;
