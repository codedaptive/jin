use crate::Report;

impl Report {
    pub fn shown_refusal(&self) -> Option<String> {
        let parts: Vec<&str> = self
            .refusal_endings
            .iter()
            .flat_map(|(body, line)| body.as_deref().into_iter().chain([line.as_str()]))
            .chain(self.refusal.as_deref())
            .collect();
        (!parts.is_empty()).then(|| parts.join("\n"))
    }
}
