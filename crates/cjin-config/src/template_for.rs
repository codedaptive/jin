use crate::{LEVELS_LINE, manifest_probe::manifest_probe};
use std::path::Path;

pub fn template_for(top: &Path) -> String {
    let tables = crate::detected_runners(top);
    if tables.is_empty() {
        let (_, unclaimed) = manifest_probe(top);
        let defaults = [("rs", "cargo"), ("py", "pytest"), ("swift", "swift")]
            .map(|(name, kind)| format!("[[runner]]\nname = \"{name}\"\nkind = \"{kind}\"\nroots = [\".\"]"))
            .join("\n\n");
        return format!("{LEVELS_LINE}\n\n{unclaimed}# Keep the runners this repository uses; a root is a folder the runner lists tests in.\n{defaults}");
    }
    format!("{LEVELS_LINE}\n\n{}", tables.join("\n\n"))
}

#[cfg(all(test, unix))]
#[path = "template_for_tests.rs"]
mod template_for_tests;
