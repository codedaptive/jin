use crate::error_exit::error_exit;

pub(super) fn init_exit(error: &str) -> i32 {
    let (1, detail, _) = error_exit(error, true) else {
        return super::command_error(error);
    };
    if let Some(line) = cjin_runner::take_held_open_line() {
        eprintln!("cjin: {line}");
    }
    eprintln!("cjin: {detail}");
    1
}
