use crate::place_cover::place_cover;
use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn unreadable_in(&self, id: &str) -> bool {
        let inside = place_cover(id, &self.scope.node(id).paths);
        self.unreadable_files.iter().any(|path| inside(path))
    }
}
