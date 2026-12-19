use serde_json::json;

pub struct Feedback {
    pub kind: String,
    pub tests: Vec<String>,
    pub nature: String,
    pub recommendation: Option<String>,
}

impl Feedback {
    pub fn text(&self) -> String {
        let head = format!("inefficient tests detected: {}", self.nature);
        match &self.recommendation {
            Some(r) => format!("{head}\nrecommendation: {r}"),
            None => head,
        }
    }

    pub fn json(&self) -> serde_json::Value {
        json!({"kind": self.kind, "tests": self.tests, "nature": self.nature, "recommendation": self.recommendation})
    }
}
