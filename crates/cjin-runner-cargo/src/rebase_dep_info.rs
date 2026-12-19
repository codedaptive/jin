use std::{fs, io, path::Path};

pub(super) fn rebase_dep_info(
    folder: &Path, from_top: &Path, from_target: &Path, to_top: &Path, to_target: &Path,
) -> io::Result<bool> {
    let mut valid = true;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_dir() {
            valid &= rebase_dep_info(&path, from_top, from_target, to_top, to_target)?;
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "d") {
            let text = fs::read_to_string(&path)?;
            let changed = rewrite(&text, [(from_target, to_target), (from_top, to_top)]);
            if changed != text {
                let stamp = entry.metadata()?.modified()?;
                fs::write(&path, &changed)?;
                fs::File::options().write(true).open(&path)?.set_modified(stamp)?;
            }
            valid &= first_target_matches(&changed, to_target);
        }
    }
    Ok(valid)
}

fn rewrite(text: &str, roots: [(&Path, &Path); 2]) -> String {
    let mut prefixes = Vec::new();
    for (from, to) in roots {
        let from = from.to_string_lossy();
        let to = to.to_string_lossy();
        if from.contains(' ') {
            prefixes.push((from.replace(' ', "\\ "), to.replace(' ', "\\ ")));
        }
        prefixes.push((from.into_owned(), to.into_owned()));
    }
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (at, _) in text.char_indices() {
        if at < copied || (at != 0 && !text.as_bytes()[at - 1].is_ascii_whitespace()) {
            continue;
        }
        for (from, to) in &prefixes {
            let Some(rest) = text[at..].strip_prefix(from) else { continue };
            if rest.is_empty() || rest.starts_with(['/', '\\', ' ', ':', '\r', '\n']) {
                out.push_str(&text[copied..at]);
                out.push_str(to);
                copied = at + from.len();
                break;
            }
        }
    }
    out.push_str(&text[copied..]);
    out
}

fn first_target_matches(text: &str, target: &Path) -> bool {
    let rule = text.lines().find_map(|line| {
        line.split_once(": ").map(|(left, _)| left).or_else(|| line.strip_suffix(':'))
    });
    let Some(left) = rule else { return true };
    let name = left.trim_start().replace("\\ ", " ");
    let path = Path::new(&name);
    !path.is_absolute() || path.starts_with(target)
}

#[cfg(test)]
#[path = "rebase_dep_info_tests.rs"]
mod tests;
