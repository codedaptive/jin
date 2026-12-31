use super::{session, Execution};

pub(crate) fn bootstrap(ctx: &Execution<'_>) -> String {
    let names: Vec<_> = ctx.config.caller_env.iter()
        .filter(|name| session::lookup(name)).collect();
    let names = serde_json::to_string(&names).unwrap();
    format!("{}\nsession_reads = observe_session({names})", include_str!("environment.py"))
}
