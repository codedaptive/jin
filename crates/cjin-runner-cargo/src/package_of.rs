use std::path::Path;

pub(super) fn package_of<'m>(meta: &'m serde_json::Value, manifest: &Path) -> Option<(&'m str, &'m str)> {
    let package = meta["packages"].as_array()?.iter()
        .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(manifest))?;
    Some((package["name"].as_str()?, package["id"].as_str()?))
}

#[cfg(test)]
#[path = "package_of_tests.rs"]
mod tests;
