use super::{inputs_not_known::inputs_not_known, Cargo};

impl Cargo<'_> {
    pub(super) fn owner_notes(&self) -> Vec<String> {
        let outside = self.outside.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut notes = Vec::new();
        for (owner, programs) in outside {
            for (program, ids) in programs {
                if ids.is_empty() {
                    continue;
                }
                let ids = ids.iter().map(String::as_str).collect::<Vec<_>>();
                notes.push(format!("{}; no listed Cargo workspace holds {owner} (rule 11.5).",
                    inputs_not_known(&program, &ids)));
            }
        }
        notes
    }
}
