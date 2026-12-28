use crate::{ToolFault, READ_ONLY_REFUSAL};

impl ToolFault {
    pub fn read_only_refusal(call: &str) -> String {
        Self::internal().error(&format!("{READ_ONLY_REFUSAL} ({call})."))
    }
}
