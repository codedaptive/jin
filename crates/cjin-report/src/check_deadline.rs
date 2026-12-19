#[derive(Debug, Clone, PartialEq)]
pub struct CheckDeadline {
    pub store_size: usize,
    pub rows_checked: usize,
    pub node: String,
    pub level: String,
    pub seconds_in: f64,
}

impl CheckDeadline {
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "store_size": self.store_size,
            "rows_checked": self.rows_checked,
            "node": self.node,
            "level": self.level,
            "seconds_in": self.seconds_in,
        })
    }

    pub fn line(&self) -> String {
        format!(
            "check-deadline: checking stored results before the first launch reached its limit at {} {} after {:.1} s: \
             {} of the {} stored rows requested were checked; checked results stand and the rest run fresh where picked.",
            self.node, self.level, self.seconds_in, self.rows_checked, self.store_size
        )
    }
}
