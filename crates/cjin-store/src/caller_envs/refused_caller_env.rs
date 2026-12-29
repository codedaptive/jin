use crate::{CallerEnv, REFUSED_RECEIPT};

pub fn refused_caller_env(env: &CallerEnv) -> Option<String> {
    let name = env.keys().find(|name| name.contains('='))?;
    Some(format!("{REFUSED_RECEIPT}the caller environment name {name} contains '=', which no environment variable can have."))
}
