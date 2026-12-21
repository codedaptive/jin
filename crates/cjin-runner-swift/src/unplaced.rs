use super::{Place, TestBuilds};

pub(crate) const UNPLACED: &str = "swift: Jin could not place its test builds in this folder (in its own .git folder, or in a .build that git ignores), so it built them in its state folder, outside the folder.";

impl TestBuilds {
    pub fn unplaced(&self) -> Option<&'static str> {
        matches!(*self.place.lock().unwrap_or_else(|e| e.into_inner()), Place::State).then_some(UNPLACED)
    }
}
