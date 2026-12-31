use crate::Refused;

impl Refused {
    pub fn unkept_root(&self, source: &str) -> bool {
        self.unkept.iter().any(|(root, _, _)| root == source)
    }
}
