pub(crate) fn module_cache(entry: &str, folder: bool) -> bool {
    matches!((entry, folder), ("ModuleCache.noindex", true) | ("Session.modulevalidation", false))
}

#[cfg(test)]
#[path = "module_cache_tests.rs"]
mod tests;
