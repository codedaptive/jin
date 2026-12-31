use std::{env::consts::EXE_EXTENSION, fs, io, path::Path};

pub(super) fn rebuild_bin_exe_users(target: &Path) -> io::Result<()> {
    let mut folders = vec![target.to_owned()];
    let mut stale = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "d") {
                let info = fs::read_to_string(&path)?;
                if info.lines().filter_map(bin_exe).any(|program| !Path::new(&program).starts_with(target)) {
                    stale.push(path.with_extension(EXE_EXTENSION));
                }
            }
        }
    }
    for executable in stale {
        match fs::remove_file(executable) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

fn bin_exe(line: &str) -> Option<String> {
    let (_, value) = line.strip_prefix("# env-dep:CARGO_BIN_EXE_")?.split_once('=')?;
    let mut path = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            path.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => path.push('\n'),
            Some('r') => path.push('\r'),
            Some('\\') => path.push('\\'),
            Some(other) => path.extend(['\\', other]),
            None => path.push('\\'),
        }
    }
    Some(path)
}

#[cfg(test)]
#[path = "rebuild_bin_exe_users_tests.rs"]
mod tests;
