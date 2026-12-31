use crate::cases::targets;
use crate::left_out_roots::left_out_roots;
use crate::prove::Run;
use crate::selection::Selection;

impl Run<'_> {
    pub(crate) fn note_left_out_roots(&mut self, id: &str, level: &str, picked: &Selection, findings: &mut Vec<String>) -> bool {
        let scope = &self.scope;
        if scope.left_out.is_empty() {
            return false;
        }
        let omitted = self.world.config.runners.iter().flat_map(|runner| {
            runner.roots.iter().flat_map(move |root| {
                targets(scope, id, runner, &root.path, picked).1.into_iter()
                    .map(move |target| (runner.name.as_str(), target))
            })
        }).inspect(|(runner, target)| {
            self.left_out_names.insert(cjin_cases::source_key(runner, target));
        });
        left_out_roots(omitted, id, level, findings)
    }
}
