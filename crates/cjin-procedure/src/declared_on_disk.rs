use crate::declared_levels::declared_levels;
use crate::declared_level::declared_level;
use crate::World;
use cjin_repo::FileStates;
use cjin_ting::TestFile;
use std::collections::BTreeMap;

pub(crate) fn declared_on_disk(world: &World, states: &FileStates, files: &[String]) -> Result<Vec<TestFile>, String> {
    let mut missing = BTreeMap::new();
    let mut tests = Vec::new();
    for file in files.iter().filter(|file| world.config.runners.iter().any(|r| r.lists(file))) {
        match std::fs::read(world.top.join(file)) {
            Ok(bytes) => {
                if let Some(level) = declared_level(&bytes, &world.config.levels) {
                    tests.push(TestFile { path: file.clone(), level: Some(level) });
                }
            }
            Err(_) => {
                missing.insert(file.clone(), states.file(file).to_string());
            }
        }
    }
    if !missing.is_empty() {
        tests.extend(declared_levels(world, &missing)?.into_iter().filter_map(|(path, level)| {
            level.map(|word| TestFile { path, level: Some(word) })
        }));
    }
    Ok(tests)
}
