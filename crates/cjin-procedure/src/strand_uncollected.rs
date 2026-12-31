use cjin_cases::{path_within, RunnerConfig, TestCase};
use cjin_discovery::{stranded_lines, MissingStore, UncollectedFile};
use cjin_rows::Row;
use std::collections::HashMap;

pub(crate) fn strand_uncollected(
    runners: &[RunnerConfig], current: &dyn Fn(&Row) -> String, db: &MissingStore, files: &mut [UncollectedFile],
) {
    let mut looked = HashMap::new();
    for file in files {
        let Some((name, _)) = file.source.split_once(':') else { continue };
        let Some(runner) = runners.iter().find(|runner| runner.name == name) else { continue };
        file.stranded = looked.entry((name.to_owned(), file.path.clone())).or_insert_with(|| {
            stranded_lines(current, db, runner, &file.path).into_iter()
                .filter(|(test, _)| TestCase::parse(test, runner).is_some_and(|case| path_within(&file.path, &case.file())))
                .map(|(_, line)| line)
                .collect::<Vec<_>>()
        }).clone();
    }
}
