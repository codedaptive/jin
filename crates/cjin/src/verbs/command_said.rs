pub(super) fn command_said(exit: i32, message: &str, stop: Option<&str>) -> String {
    match (exit, stop) {
        (5, Some(line)) => format!("cjin: {message}\n{line} Repeat the same command."),
        (5, None) => format!("cjin: {message}\nRepeat the same command."),
        (_, Some(line)) => format!("{line}\ncjin: {message}"),
        (_, None) => format!("cjin: {message}"),
    }
}
