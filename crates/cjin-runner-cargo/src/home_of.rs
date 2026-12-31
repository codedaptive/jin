use super::{home::Home, owner_home::owner_home, Cargo};
use cjin_runner::{RunFault, StepFault};

impl Cargo<'_> {
    pub(super) fn home_of(&self, owner: &str) -> Result<Home, StepFault> {
        let roots = self.ctx.config.runners.iter().filter(|runner| runner.kind == "cargo")
            .flat_map(|runner| &runner.roots).map(|root| root.path.as_str());
        if roots.clone().any(|root| root == owner) {
            return Ok(Home::Root);
        }
        let manifest = self.ctx.evaluator.top().join(owner).join("Cargo.toml");
        let mut first_error = None;
        for root in roots {
            let meta = match self.workspace_meta(root) {
                Ok(meta) => meta,
                Err(stop @ StepFault::Run(RunFault::Stopped(..))) => {
                    self.carry_meta_fault(root, owner);
                    return Err(stop);
                }
                Err(error) => {
                    first_error.get_or_insert((error, root));
                    continue;
                }
            };
            if let Some(id) = owner_home(&meta, &manifest) {
                return Ok(Home::Built { root: root.into(), workspace: self.workspace_of(root)?, id });
            }
        }
        let Some((error, root)) = first_error else { return Ok(Home::Unknown) };
        self.carry_meta_fault(root, owner);
        Err(error)
    }
}
