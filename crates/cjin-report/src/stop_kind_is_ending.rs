use crate::StopKind;

impl StopKind {
    pub fn is_ending(self) -> bool {
        matches!(self, StopKind::Told | StopKind::Bound | StopKind::PassedOver)
    }
}
