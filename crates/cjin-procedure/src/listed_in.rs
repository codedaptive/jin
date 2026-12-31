use crate::scope::within;
use crate::World;
use cjin_cases::TestCase;

pub(crate) fn listed_in(world: &World, file: &str) -> Result<Option<Vec<String>>, String> {
    if file.ends_with('/') { return Ok(None); }
    let mut listed = None;
    for runner in &world.config.runners {
        for root in runner.roots.iter().filter(|root| within(std::slice::from_ref(&root.path), file)) {
            let source = format!("{}:{}", runner.name, root.path);
            let Some(inventory) = cjin_discovery::matching_inventory(world.store, &source, &|row| world.rows.current(row))
                .map_err(|e| format!("4:{e}"))? else { continue };
            let tests = listed.get_or_insert_with(Vec::new);
            for test in inventory.tests {
                let Some(case) = TestCase::parse(&test, runner) else { return Ok(None) };
                if world.runners.runner(&runner.kind).file_of(&case)? == file {
                    tests.push(test);
                }
            }
        }
    }
    Ok(listed)
}
