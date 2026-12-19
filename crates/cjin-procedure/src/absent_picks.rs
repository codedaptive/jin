use crate::file_present::file_present;
use crate::scope::Scope;
use crate::select::Selection;
use crate::World;
use cjin_rows::{ABSENT, STAT};

pub(crate) fn absent_picks(world: &World, scope: &Scope, picked: &mut Selection) -> Result<(), String> {
    let on_disk = |path: &str| world.rows.checked_now(STAT, path) != ABSENT;
    let mut absent = Vec::new();
    for test in picked.ids.keys() {
        if let Some(file) = crate::write::file_of(world, test)?.filter(|f| !file_present(&scope.states, &on_disk, f)) {
            absent.push((test.clone(), file));
        }
    }
    for (test, file) in absent {
        if let Some(why) = picked.ids.remove(&test) {
            picked.absent.insert(test, (file, why));
        }
    }
    Ok(())
}
