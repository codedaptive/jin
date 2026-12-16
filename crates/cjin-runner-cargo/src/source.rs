//! Locate the source behind a libtest name without changing the stored test identity.
use super::Cargo;
use cjin_cases::{TestCase, TestKind};
use std::path::Path;

impl Cargo<'_> {
    /// Cargo names the target root, including custom paths. Follow conventional external
    /// modules as far as their source files exist. Inline modules stay in their parent. A doctest is written in the
    /// file rustdoc names it by (`src/lib.rs - item (line N)`, relative to its package or to the workspace) when that file is visible.
    pub fn test_file(&self, case: &TestCase) -> Result<String, String> {
        let TestKind::Cargo { root, kind, target, name } = &case.kind else { return Ok(case.file()) };
        if kind == "doc" {
            let path = name.split(" - ").next().unwrap_or_default().replace('\\', "/");
            let named = [cjin_cases::path_join(root, &path), path].into_iter().find(|file| self.visible.contains(file));
            return Ok(named.unwrap_or_else(|| case.file()));
        }
        let top = self.ctx.evaluator.top();
        let manifest = top.join(root).join("Cargo.toml");
        if !manifest.is_file() { return Ok(case.file()); }
        let metadata = self.workspace_meta(root)?;
        let source = metadata["packages"].as_array().into_iter().flatten()
            .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(&manifest))
            .and_then(|p| p["targets"].as_array()).into_iter().flatten()
            .find(|t| t["name"] == *target && (t["kind"][0] == "test") == (kind == "test"))
            .and_then(|t| t["src_path"].as_str()).and_then(|p| Path::new(p).strip_prefix(top).ok());
        let Some(source) = source else { return Ok(case.file()) };
        let mut file = source.to_string_lossy().replace('\\', "/");
        let mut dir = source.parent().unwrap_or(Path::new("")).to_owned();
        let mut parts = name.split("::").peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() { break; }
            dir.push(part);
            for path in [dir.with_extension("rs"), dir.join("mod.rs")] {
                let candidate = path.to_string_lossy().replace('\\', "/");
                if self.visible.contains(&candidate) {
                    file = candidate;
                    break;
                }
            }
        }
        Ok(file)
    }
}
