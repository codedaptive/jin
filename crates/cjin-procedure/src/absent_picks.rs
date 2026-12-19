use crate::scope::{within, Scope};
use crate::select::Selection;
use crate::World;

pub(crate) fn absent_picks(world: &World, scope: &Scope, picked: &mut Selection) {
    let absent: Vec<String> = picked.ids.keys().filter(|test| {
        matches!(crate::write::file_of(world, test), Ok(Some(file)) if !present(scope, &file))
    }).cloned().collect();
    for test in absent {
        if let Some(why) = picked.ids.remove(&test) {
            picked.absent.insert(test, why);
        }
    }
}

fn present(scope: &Scope, file: &str) -> bool {
    let folder = [file.trim_end_matches('/').to_string()];
    scope.states.file(file) != cjin_rows::ABSENT || scope.states.0.iter().any(|(f, s)| s != cjin_rows::ABSENT && within(&folder, f))
}
