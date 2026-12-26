use std::path::Path;

pub fn template_for(top: &Path) -> String {
    let mut tables = crate::detected_runners(top);
    if tables.is_empty() {
        tables = ["rs\"\nkind = \"cargo", "py\"\nkind = \"pytest", "swift\"\nkind = \"swift"].iter()
            .map(|kind| format!("[[runner]]\nname = \"{kind}\"\nroots = [\".\"]")).collect();
        return format!("{}\n\n# Keep the runners this repository uses; a root is a folder the runner lists tests in.\n{}",
            crate::LEVELS_LINE, tables.join("\n\n"));
    }
    format!("{}\n\n{}", crate::LEVELS_LINE, tables.join("\n\n"))
}

#[cfg(test)]
#[path = "template_for_tests.rs"]
mod template_for_tests;
