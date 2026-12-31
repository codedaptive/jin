use crate::World;

pub(crate) fn owner_file(world: &World, test: &str) -> Result<Option<String>, cjin_runner::RunFault> {
    crate::owner_of::owner_of(world.config, world.runners, test, true)
}
