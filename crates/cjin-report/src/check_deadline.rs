#[derive(Debug, Clone, PartialEq)]
pub struct CheckDeadline {
    pub rows_to_check: usize,
    pub rows_checked: usize,
    pub node: String,
    pub level: String,
    pub seconds_in: f64,
}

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

    pub fn line(&self) -> String {
        format!(
            "check-deadline: checking stored results before the first launch reached its limit at {} {} after {:.1} s: \
             {} of {} checked; checked results stand and nothing unchecked answers.",
            self.node, self.level, self.seconds_in, self.rows_checked, self.rows_to_check
        )
    }
}
