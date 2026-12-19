use crate::held_open::HELD;

pub fn take_held_open_line() -> Option<String> {
    let programs = std::mem::take(&mut *HELD.lock().unwrap_or_else(|e| e.into_inner()));
    procio::held_open_line(programs.iter().map(String::as_str))
}
