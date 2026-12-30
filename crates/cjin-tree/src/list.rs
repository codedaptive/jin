use crate::{stored_list_digest, CommitTree};

impl CommitTree {
    pub fn list(&self, rel: &str, passed_over: impl Fn(&str, bool) -> bool) -> String {
        let key = rel.trim_end_matches('/');
        let kept = self.members.get(key).map(|names| names.iter().filter(|name| {
            let child = if key == "." { (*name).clone() } else { format!("{key}/{name}") };
            !passed_over(&child, self.is_folder(&child))
        }).map(String::as_str));
        stored_list_digest(key, true, kept)
    }
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod list_tests;
