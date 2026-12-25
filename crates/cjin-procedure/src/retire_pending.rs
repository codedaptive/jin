use crate::stored::Stored;
use crate::World;

impl Stored {
    pub(crate) fn retire_pending(&self, world: &World) -> Result<(), String> {
        if self.retired.is_empty() {
            return Ok(());
        }
        world.store.clear_pending(&self.retired.iter().map(String::as_str).collect::<Vec<_>>())
    }
}
