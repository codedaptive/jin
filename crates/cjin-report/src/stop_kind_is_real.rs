use crate::StopKind;

impl StopKind {
    pub fn is_real(self) -> bool {
        matches!(self, StopKind::Failed | StopKind::Listing | StopKind::NotProven | StopKind::Disputed)
    }
}
