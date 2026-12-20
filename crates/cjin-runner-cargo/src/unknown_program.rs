use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(super) fn unknown_program<'a>(
    images: impl IntoIterator<Item = &'a PathBuf>,
    top: &Path,
    tracked: &BTreeSet<String>,
    resolve: impl Fn(&Path) -> PathBuf,
    private: impl Fn(&Path) -> bool,
    cargo_output: impl Fn(&Path, &Path) -> bool,
    is_file: impl Fn(&Path) -> bool,
) -> BTreeSet<&'a Path> {
    images.into_iter().filter_map(|image| {
        let file = resolve(image);
        let relative = file.strip_prefix(top).or_else(|_| image.strip_prefix(top)).ok()?;
        if private(&file) || private(image) || cargo_output(&file, image)
            || tracked.contains(&cjin_cases::normal_path(&relative.to_string_lossy()))
            || is_file(&image.with_extension("d"))
        {
            return None;
        }
        Some(image.as_path())
    }).collect()
}

#[cfg(test)]
#[path = "unknown_program_tests.rs"]
mod tests;
