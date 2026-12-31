use crate::place_cover::place_cover;
use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn uncollected_in(&self, id: &str) -> usize {
        let inside = place_cover(id, &self.scope.node(id).paths);
        self.uncollected_files.iter().filter(|path| inside(path)).count()
    }
}
