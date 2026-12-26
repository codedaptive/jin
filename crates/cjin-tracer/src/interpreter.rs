use std::path::Path;

const NAMES: [&str; 8] = ["node", "ruby", "perl", "php", "sh", "bash", "zsh", "dash"];

pub fn interpreter(image: &Path, top: &Path, build_folders: &[&Path]) -> bool {
    named(image) && !build_folders.iter().any(|dir| image.starts_with(dir)) && !build_output(image, top)
}

fn named(image: &Path) -> bool {
    let Some(name) = image.file_name().and_then(|name| name.to_str()).map(str::to_ascii_lowercase) else { return false };
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    NAMES.contains(&name) || name.strip_prefix("python").is_some_and(|version| {
        version.is_empty()
            || version.starts_with(|c: char| c.is_ascii_digit())
                && version.trim_end_matches(['d', 'm', 't']).chars().all(|c| c.is_ascii_digit() || c == '.')
    })
}

fn build_output(image: &Path, top: &Path) -> bool {
    image.strip_prefix(top).ok().and_then(Path::parent)
        .is_some_and(|dir| dir.components().any(|part| part.as_os_str() == "target" || part.as_os_str() == ".build"))
}
