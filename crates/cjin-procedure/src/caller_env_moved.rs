use crate::caller_env_now::caller_env_now;
use crate::World;
use cjin_store::Receipt;

pub(crate) fn caller_env_moved(world: &World, receipt: &Receipt) -> Result<Option<String>, String> {
    if world.config.caller_env.is_empty() {
        return Ok(None);
    }
    let stored = world.store.caller_env_of_receipt(&receipt.id()).map_err(|e| format!("4:{e}"))?;
    let now = caller_env_now(world);
    for name in &world.config.caller_env {
        match stored.as_ref().and_then(|env| env.get(name)) {
            None => return Ok(Some(format!("caller_env {name} was added"))),
            Some(value) if value != &now[name] => return Ok(Some(format!("caller_env {name} changed"))),
            _ => {}
        }
    }
    Ok(None)
}
