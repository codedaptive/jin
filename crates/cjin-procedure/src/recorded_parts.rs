use cjin_store::{Observation, Recorded};

pub fn recorded_parts(history: &[Recorded]) -> (Vec<Observation>, Vec<(String, String)>) {
    let mut readable = Vec::new();
    let mut own = Vec::new();
    for recorded in history {
        match recorded {
            Recorded::Read(row) => readable.push(row.clone()),
            Recorded::Damaged(damaged) => own.push((damaged.id.clone(), damaged.reason.clone())),
        }
    }
    (readable, own)
}

#[cfg(test)]
#[path = "recorded_parts_tests.rs"]
mod tests;
