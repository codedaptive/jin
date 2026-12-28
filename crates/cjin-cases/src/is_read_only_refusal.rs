use crate::{ToolFault, READ_ONLY_REFUSAL};

impl ToolFault {
    pub fn is_read_only_refusal(text: &str) -> bool {
        Self::from_text(text).is_some_and(|fault| fault.reason == Self::internal().reason)
            && Self::cause(text).is_some_and(|cause| cause.starts_with(READ_ONLY_REFUSAL))
    }
}
