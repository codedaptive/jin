use crate::judged::Judged;
use crate::World;

impl Judged {
    pub(crate) fn retire_pending(&self, world: &World) -> Result<(), String> {
        if self.retired.is_empty() {
            return Ok(());
        }
        world.store.clear_pending(&self.retired.iter().map(String::as_str).collect::<Vec<_>>())
            .map_err(|e| crate::store_write_fault::store_write_fault(&e))
    }
}
