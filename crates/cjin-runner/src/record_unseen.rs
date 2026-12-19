use crate::UnseenProgram;
use std::sync::Mutex;

pub fn record_unseen(list: &Mutex<Vec<UnseenProgram>>, program: UnseenProgram) {
    let mut unseen = list.lock().unwrap_or_else(|e| e.into_inner());
    if !unseen.contains(&program) {
        unseen.push(program);
    }
}
