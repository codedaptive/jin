use cjin_cases::JinConfig;

pub(crate) fn root_listings_saved(config: &JinConfig, saved: &[String]) -> usize {
    saved.iter().filter(|source| config.runners.iter().any(|runner| {
        runner.roots.iter().any(|root| **source == cjin_cases::source_key(&runner.name, &root.path))
    })).count()
}
