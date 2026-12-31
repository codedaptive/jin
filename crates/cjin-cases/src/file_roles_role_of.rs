use crate::{FileRole, FileRoles};

impl FileRoles {
    pub fn role_of(&self, file: &str) -> Option<FileRole> {
        file.match_indices('/').map(|(end, _)| &file[..=end]).chain([file])
            .filter_map(|key| self.0.get(key).copied())
            .reduce(|role, next| if role == FileRole::TestFile { role } else { next })
    }
}
