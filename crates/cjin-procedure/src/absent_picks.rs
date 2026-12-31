use crate::file_present::file_present;
use crate::scope::Scope;
use crate::selection::Selection;
use crate::World;

pub(crate) fn absent_picks(world: &World, scope: &Scope, picked: &mut Selection) -> Result<(), cjin_runner::RunFault> {
    let mut absent = Vec::new();
    for test in picked.ids.keys() {
        if let Some(file) = crate::write::file_of(world, test)? {
            if file_present(&scope.states, world.rows, &file) == Some(false) {
                absent.push((test.clone(), file));
            }
        }
    }
    for (test, file) in absent {
        if let Some(why) = picked.ids.remove(&test) {
            picked.absent.insert(test, (file, why));
        }
    }
    Ok(())
}
