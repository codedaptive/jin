use crate::World;
use cjin_rows::{ENV, UNSET};
use cjin_store::{CallerEnv, CallerEnvValue};

pub(crate) fn caller_env_now(world: &World) -> CallerEnv {
    world.config.caller_env.iter().map(|name| {
        let hash = world.rows.now(ENV, name).hash;
        (name.clone(), if hash == UNSET { CallerEnvValue::Unset } else { CallerEnvValue::Digest(hash) })
    }).collect()
}
