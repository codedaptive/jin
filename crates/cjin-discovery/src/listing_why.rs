use crate::Refused;

impl Refused {
    pub fn listing_why(&self, source: &str) -> String {
        let prefix = format!("{source}:");
        self.whole.iter().find(|message| message.starts_with(&prefix)).cloned()
            .unwrap_or_else(|| format!("{source}: its listing failed"))
    }
}
