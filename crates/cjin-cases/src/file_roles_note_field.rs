use crate::FileRoles;

impl FileRoles {
    pub fn note_field(&self) -> String {
        serde_json::to_string(self).expect("a string-keyed map of unit variants always serializes to JSON")
    }
}
