use super::*;

#[test]
fn module_cache_matches_the_module_cache_folder_and_the_validation_file_only() {
    for (entry, folder, want) in [
        ("ModuleCache.noindex", true, true),
        ("ModuleCache.noindex", false, false),
        ("Session.modulevalidation", false, true),
        ("Session.modulevalidation", true, false),
        ("ModuleCache.noindexed", true, false),
        ("ModuleCache", true, false),
    ] {
        assert_eq!(module_cache(entry, folder), want, "{entry}, folder={folder}");
    }
}
