use crate::held_open::HELD;

pub fn take_held_open_line() -> Option<String> {
    let programs = std::mem::take(&mut *HELD.lock().unwrap_or_else(|e| e.into_inner()));
    let (names, lists): (Vec<_>, Vec<_>) = programs.into_iter().unzip();
    let holders: Vec<_> = lists.into_iter().flatten().collect();
    procio::held_open_line_by(names.iter().map(String::as_str), &holders)
}
