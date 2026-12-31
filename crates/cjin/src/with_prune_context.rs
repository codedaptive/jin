use crate::context::Context;
use cjin_procedure::{PruneContext, Runners};

pub(crate) fn with_prune_context<T>(
    ctx: &Context, runners: Option<&dyn Runners>, body: impl FnOnce(&PruneContext<'_>) -> T,
) -> T {
    let events = |_| cjin_rows::WatchedChanges::default();
    let (ting, listing);
    let runners = match runners {
        Some(runners) => runners,
        None => {
            ting = cjin_ting_cli::CliTing::from_env(&ctx.repo.top);
            listing = crate::runners::Runners::for_listing(ctx, &events, &ting);
            &listing
        }
    };
    body(&PruneContext {
        top: &ctx.repo.top, config: &ctx.config, repo: &cjin_repo_git::Git, runners,
    })
}
