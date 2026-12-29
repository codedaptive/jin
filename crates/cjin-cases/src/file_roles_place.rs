use crate::{FileRole, FileRoles};

impl FileRoles {
    pub fn place(&mut self, file: &str, role: FileRole) {
        if self.0.get(file) != Some(&FileRole::TestFile) {
            self.0.insert(file.to_owned(), role);
        }
    }
}
