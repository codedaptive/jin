use crate::{prove::Run, Declared};
use std::collections::{BTreeMap, BTreeSet};

type Wanted = (BTreeMap<String, Declared>, BTreeMap<String, BTreeSet<String>>);

impl Run<'_> {
    pub(crate) fn feedback_wanted(&self) -> Result<Wanted, cjin_runner::RunFault> {
        let world = self.world;
        let scope = &self.scope;
        let without_level = crate::without_level::without_level(
            &scope.tree, self.ask.zone.is_some(),
            &|file| scope.moved.contains(file) || scope.changed.values().any(|c| c.files.iter().any(|x| x == file)),
            &scope.left_out, &scope.left_out_folders, &world.config.runners, &|files| {
                let states = files.into_iter().map(|file| {
                    let state = scope.states.file(&file).to_string();
                    (file, state)
                }).collect();
                crate::current_declared::current_declared(world.repo, world.top, &world.config.levels, &states)
            },
        )?;
        let feedback = crate::feedback_targets::feedback_targets(
            &world.config.runners, &without_level.keys().cloned().collect(), &scope.left_out, &scope.left_out_folders,
        );
        Ok((without_level, feedback))
    }
}
