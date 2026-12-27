use super::{BoundLeft, Report};

impl Report {
    pub fn bound_left_work(&self) -> bool {
        self.bound_left_unknown || self.bound_left != BoundLeft::default()
    }
}
