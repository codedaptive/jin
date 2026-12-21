use crate::Runners;
use cjin_cases::JinConfig;
use cjin_repo::Repository;
use cjin_store::{Live, Prune};
use std::path::Path;

pub struct PruneContext<'a> {
    pub top: &'a Path,
    pub config: &'a JinConfig,
    pub repo: &'a dyn Repository,
    pub runners: &'a dyn Runners,
}

pub fn prune_request(ctx: &PruneContext<'_>) -> Result<Prune, String> {
    let live = match ctx.repo.live_set(ctx.top) {
        Ok(Some(mut set)) => {
            set.folders.insert(ctx.top.canonicalize().unwrap_or_else(|_| ctx.top.to_path_buf()));
            Some(Live {
                folders: set.folders.into_iter().collect(),
                commits: set.commits.into_iter().collect(),
            })
        }
        Err(e) if cjin_runner::ended_by_stop(&e) => return Err(e),
        Ok(None) | Err(_) => None,
    };
    Ok(Prune {
        versions: ctx.config.runners.iter()
            .map(|runner| (runner.name.clone(), ctx.runners.versions(&runner.kind)))
            .collect(),
        live,
    })
}
