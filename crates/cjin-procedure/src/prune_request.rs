use crate::{PruneContext, PruneStop};
use cjin_runner::RunFault;
use cjin_store::{Live, Prune};

pub fn prune_request(ctx: &PruneContext<'_>) -> Result<Prune, PruneStop> {
    let live = match ctx.repo.live_set(ctx.top) {
        Ok(Some(mut set)) => {
            set.folders.insert(ctx.top.canonicalize().unwrap_or_else(|_| ctx.top.to_path_buf()));
            Some(Live {
                folders: set.folders.into_iter().collect(),
                commits: set.commits.into_iter().collect(),
            })
        }
        Err(RunFault::Stopped(kind, text)) => return Err(PruneStop { kind, text }),
        Ok(None) | Err(_) => None,
    };
    Ok(Prune {
        versions: ctx.config.runners.iter()
            .flat_map(|runner| runner.roots.iter().filter_map(move |root| {
                let root = cjin_runner::root_key(&root.path);
                let tools = ctx.runners.versions(runner, &root)?;
                Some(((runner.name.clone(), root), tools))
            }))
            .collect(),
        live,
    })
}
