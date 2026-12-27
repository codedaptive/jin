use crate::{names_hash, CommitTree};

impl CommitTree {
    pub fn list(&self, rel: &str, passed_over: impl Fn(&str, bool) -> bool) -> String {
        let key = if rel == "." { "" } else { rel.trim_end_matches('/') };
        let Some(names) = self.members.get(key) else { return cjin_rows::ABSENT.to_string() };
        names_hash(names.iter().filter_map(|name| {
            let child = if key.is_empty() { name.clone() } else { format!("{key}/{name}") };
            (!passed_over(&child, self.is_folder(&child))).then_some((name.as_str(), None))
        }))
    }
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod list_tests;
