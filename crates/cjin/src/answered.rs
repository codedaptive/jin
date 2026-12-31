use crate::internal_path::INTERNAL_PATH;
use crate::output_deadline::OUTPUT_DEADLINE;
use crate::stop_exit::stop_exit;
use crate::unwritten::Unwritten;

pub(crate) fn answered(result: Result<(), Unwritten>, exit: i32) -> (i32, Vec<String>) {
    let lines = match result {
        Ok(()) | Err(Unwritten::Closed) => return (exit, vec![]),
        Err(Unwritten::Stopped) => return (stop_exit(exit, true), vec![]),
        Err(Unwritten::Blocked) => vec![
            format!(
                "cjin: the answer was not read within {} s; Jin stopped writing it.",
                OUTPUT_DEADLINE.as_secs()
            ),
            "tool fault: output-blocked; slower path: the same command, with its standard output read as it comes or sent to a file; the saved results answer it without running the tests again".into(),
        ],
        Err(Unwritten::Failed(error)) => vec![
            format!("cjin: stdout: {error}"),
            format!("tool fault: internal; slower path: {INTERNAL_PATH}"),
        ],
    };
    (if exit == 1 { 1 } else { 4 }, lines)
}
