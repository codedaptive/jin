use cjin_cases::{path_within, RunnerConfig};

pub(crate) fn own_root(runners: &[RunnerConfig], source: &str) -> String {
    let Some((name, path)) = source.split_once(':') else { return source.to_owned() };
    runners.iter().filter(|runner| runner.name == name)
        .flat_map(|runner| &runner.roots)
        .filter(|root| path_within(&root.path, path))
        .max_by_key(|root| root.path.len())
        .map_or_else(|| source.to_owned(), |root| format!("{name}:{}", root.path))
}
