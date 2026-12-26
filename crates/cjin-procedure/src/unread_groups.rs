use crate::unread::Unread;

impl Unread {
    pub fn groups(&self) -> Vec<Vec<String>> {
        self.newest.iter().map(|reason| vec![reason.clone()]).chain(self.records.iter().cloned()).collect()
    }
}

#[cfg(test)]
#[path = "unread_groups_tests.rs"]
mod tests;
