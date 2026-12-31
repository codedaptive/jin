use crate::World;

pub(crate) fn config_digest_now(world: &World) -> String {
    cjin_rows::program_hash(cjin_cases::listing_settings(world.config).as_bytes())
}
