use crate::{path_within, source_key, RunnerConfig};

pub fn own_root(runners: &[RunnerConfig], source: &str) -> String {
    let Some((name, written)) = source.split_once(':') else { return source.to_owned() };
    let Some(path) = cjin_rows::read_name(written) else { return source.to_owned() };
    runners.iter().filter(|runner| runner.name == name)
        .flat_map(|runner| &runner.roots)
        .filter(|root| path_within(&root.path, path))
        .max_by_key(|root| root.path.len())
        .map_or_else(|| source.to_owned(), |root| source_key(name, &root.path))
}
