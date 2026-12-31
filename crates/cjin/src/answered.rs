use crate::fault_ending::fault_ending;
use crate::internal_path::INTERNAL_PATH;
use crate::output_deadline::OUTPUT_DEADLINE;
use crate::stop_exit::stop_exit;
use crate::unwritten::Unwritten;

pub(crate) fn answered(
    result: Result<(), Unwritten>,
    exit: i32,
    held: impl FnOnce() -> Option<String>,
) -> (i32, Vec<String>) {
    let text = match result {
        Ok(()) | Err(Unwritten::Closed) => return (exit, vec![]),
        Err(Unwritten::Stopped) => return (stop_exit(exit, true), vec![]),
        Err(Unwritten::Blocked) => format!(
            "the answer was not read within {} s; Jin stopped writing it.\ntool fault: output-blocked; slower path: the same command, with its standard output read as it comes or sent to a file; the saved results answer it without running the tests again",
            OUTPUT_DEADLINE.as_secs()
        ),
        Err(Unwritten::Failed(error)) => {
            format!("stdout: {error}\ntool fault: internal; slower path: {INTERNAL_PATH}")
        }
    };
    (if exit == 1 { 1 } else { 4 }, fault_ending(held(), &text).lines().map(String::from).collect())
}
