use crate::CommitTree;

impl CommitTree {
    pub fn is_folder(&self, rel: &str) -> bool {
        self.members.contains_key(if rel == "." { "" } else { rel.trim_end_matches('/') })
    }
}

#[cfg(test)]
#[path = "is_folder_tests.rs"]
mod is_folder_tests;
