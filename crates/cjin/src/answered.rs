use crate::output_deadline::OUTPUT_DEADLINE;
use crate::unwritten::Unwritten;

pub(crate) fn answered(result: Result<(), Unwritten>, exit: i32) -> (i32, Vec<String>) {
    let lines = match result {
        Ok(()) | Err(Unwritten::Closed) => return (exit, vec![]),
        Err(Unwritten::Stopped) => return (if matches!(exit, 1 | 4) { exit } else { 5 }, vec![]),
        Err(Unwritten::Blocked) => vec![
            format!(
                "cjin: the answer was not read within {} s; Jin stopped writing it.",
                OUTPUT_DEADLINE.as_secs()
            ),
            "tool fault: output-blocked; slower path: the same command, with its standard output read as it comes or sent to a file; the saved results answer it without running the tests again".into(),
        ],
        Err(Unwritten::Failed(error)) => vec![
            format!("cjin: stdout: {error}"),
            "tool fault: internal; slower path: the tests run by their own tool, without Jin".into(),
        ],
    };
    (if exit == 1 { 1 } else { 4 }, lines)
}
