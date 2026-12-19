use crate::CheckDeadline;

impl CheckDeadline {
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "rows_to_check": self.rows_to_check,
            "rows_checked": self.rows_checked,
            "node": self.node,
            "level": self.level,
            "seconds_in": self.seconds_in,
        })
    }
}
