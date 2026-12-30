use crate::{BuildFor, Cargo};

impl Cargo<'_> {
    pub(super) fn program_targets<'a>(&self, manifest: &str, owners: &[(String, String)], home: &'a str, purpose: BuildFor<'a>)
        -> (Vec<String>, Vec<String>, Option<&'a str>) {
        let mut args = ["build", "--profile", "test", "--keep-going", "--message-format=json", "--manifest-path",
            manifest].map(String::from).to_vec();
        let mut wanted = Vec::new();
        for (owner, id) in owners {
            wanted.push(owner.clone());
            args.extend(["-p".into(), id.clone()]);
        }
        args.push("--bins".into());
        let listing = match purpose {
            BuildFor::Run => None,
            BuildFor::Listing(root) => Some(root),
            BuildFor::Prebuild => Some(home),
        };
        (args, wanted, listing.filter(|_| self.store.deferred()))
    }
}

#[cfg(test)]
#[path = "program_targets_tests.rs"]
mod tests;
