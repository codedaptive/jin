use super::Guard;

pub struct ChecksPassed;

impl Guard for ChecksPassed {
    fn passed(&self) -> bool {
        true
    }
}
