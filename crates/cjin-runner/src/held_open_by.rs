use crate::held_open::HELD;

pub fn held_open_by(program: &str, holders: &[procio::Holder]) {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    held.entry(program.to_owned()).or_default().extend_from_slice(holders);
}
