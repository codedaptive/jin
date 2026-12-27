use crate::fault_ending::fault_ending;

pub(super) fn command_ending(exit: i32, message: &str, stop: Option<String>, held: Option<String>) -> String {
    match (exit, stop) {
        (1, stop) => held.into_iter()
            .chain(stop)
            .chain([format!("cjin: {message}")])
            .collect::<Vec<_>>()
            .join("\n"),
        (5, stop) => held.into_iter()
            .chain((!message.is_empty()).then(|| format!("cjin: {message}")))
            .chain(stop.and_then(super::stop_ending::stop_ending))
            .collect::<Vec<_>>()
            .join("\n"),
        (_, Some(line)) => fault_ending(held, &format!("{line}\n{message}")),
        (_, None) => fault_ending(held, message),
    }
}

#[cfg(test)]
#[path = "command_ending_tests.rs"]
mod tests;
