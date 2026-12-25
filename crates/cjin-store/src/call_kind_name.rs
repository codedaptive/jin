use crate::CallKind;

impl CallKind {
    pub fn name(self) -> &'static str {
        match self {
            CallKind::Prove => "prove",
            CallKind::Init => "init",
            CallKind::Forget => "forget",
        }
    }
}
