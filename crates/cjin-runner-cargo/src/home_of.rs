use super::{home::Home, owner_home::OwnerHome, workspace_meta::workspace_of, Cargo};

impl Cargo<'_> {
    pub(super) fn home_of(&self, owner: &str, end: Option<std::time::Instant>) -> Result<Home, String> {
        let roots = self.ctx.config.runners.iter().filter(|runner| runner.kind == "cargo")
            .flat_map(|runner| &runner.roots).map(|root| root.path.as_str());
        if roots.clone().any(|root| root == owner) {
            return Ok(Home::Root);
        }
        let manifest = self.ctx.evaluator.top().join(owner).join("Cargo.toml");
        let mut first_error = None;
        for root in roots {
            let meta = match self.workspace_meta(root, end) {
                Ok(meta) => meta,
                Err(error) => {
                    first_error.get_or_insert(error);
                    continue;
                }
            };
            match OwnerHome::in_meta(&meta, &manifest) {
                Some(OwnerHome::Member) => return Ok(Home::Root),
                Some(OwnerHome::Dependency(id)) => return Ok(Home::Built {
                    root: root.into(), workspace: workspace_of(self, root), id,
                }),
                None => continue,
            }
        }
        first_error.map_or(Ok(Home::Unknown), Err)
    }
}

#[cfg(test)]
#[path = "home_of_tests.rs"]
mod tests;
