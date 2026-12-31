use crate::FileRoles;

impl FileRoles {
    pub fn from_note_field(field: &str) -> Option<FileRoles> {
        serde_json::from_str(field).ok()
    }
}
