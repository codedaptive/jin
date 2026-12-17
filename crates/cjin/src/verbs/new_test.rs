//! `cjin new-test <path> --level <word> [--print]` (ruling 44).
use super::remaining::remaining;
use crate::context::load_config;
use cjin_cases::JinConfig;
use cjin_nodes::{Tree, ROOT};
use std::path::{Component, Path, PathBuf};

/// Creates the new test file `<path>` holding only its declaration line in its language's comment form, and prints
/// the placement check, what remains to do and the `prove` command to run after. With `--print`, prints the line and
/// the placement check and creates nothing. Exit 3, creating nothing, when the file exists, when the level is not one
/// of jin.toml's, when the level faces a zone and the path lies in none, or when Jin does not know the language's
/// comment form. An existing file is never changed.
pub(crate) fn new_test(args: &[String]) -> i32 {
    match run(args) {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(e) if e.starts_with("4:") => {
            eprintln!("cjin: {}", &e[2..]);
            4
        }
        Err(e) => {
            eprintln!("cjin: {}", e.strip_prefix("3:").unwrap_or(&e));
            3
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let usage = "new-test needs <path> --level <word>, and takes --print.";
    let (mut path, mut level, mut print) = (None, None, false);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--print" => print = true,
            "--level" => level = Some(rest.next().filter(|w| !w.starts_with("--")).ok_or(usage)?.clone()),
            other if other.starts_with("--") => return Err(format!("3:new-test does not take {other}. {usage}")),
            other if path.is_none() => path = Some(other.to_string()),
            other => return Err(format!("3:new-test takes one path; {other} is a second. {usage}")),
        }
    }
    let (Some(path), Some(level)) = (path, level) else { return Err(format!("3:{usage}")) };
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = cjin_repo_git::open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    let file = relative(&repo.top, &cwd, &path).ok_or_else(|| format!("3:{path} is not inside the repository at {}.", repo.top.display()))?;
    let line = cjin_procedure::declaration_line(&file, &level).ok_or_else(|| {
        format!("3:Jin does not know how a comment is written in {file}. Name the file with its language's extension (.rs, .py, .swift, ...).")
    })?;
    if repo.top.join(&file).exists() {
        return Err(format!("3:{file} exists. Jin creates only a new test file and never changes an existing one; to declare its level, add this line yourself {}: {line}", cjin_procedure::PLACE));
    }
    let (owner, placement) = place(&config, &file, &level)?;
    super::linked_away::linked_away(&repo.top, &file, &config)?;
    let mut out = format!("{file}\n  line:      {line} (it stays {}: Ting does not record one written after code)\n  placement: {placement}\n", cjin_procedure::PLACE);
    if print {
        out.push_str("--print: nothing was created.\n");
    } else {
        let full = repo.top.join(&file);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("4:{}: {e}", parent.display()))?;
        }
        let mut created = std::fs::OpenOptions::new().write(true).create_new(true).open(&full)
            .map_err(|e| format!("3:{file}: {e}; nothing was written."))?;
        std::io::Write::write_all(&mut created, format!("{line}\n").as_bytes()).map_err(|e| format!("4:{file}: {e}"))?;
        out.push_str(&format!("created {file}, holding the declaration line only.\n"));
    }
    out.push_str("still to do:\n");
    for (n, step) in remaining(&config, &file, &repo.top).iter().enumerate() {
        out.push_str(&format!("  {}. {step}\n", n + 1));
    }
    let zone = owner.strip_prefix("zone:").map(|z| format!(" --zone {z}")).unwrap_or_default();
    out.push_str(&format!("then run: cjin prove --level {level}{zone}\n"));
    Ok(out)
}

/// The node a test of `level` in `file` belongs to and the placement line; Err `3:` when the level is not listed or
/// faces a zone while the file lies in none.
fn place(config: &JinConfig, file: &str, level: &str) -> Result<(String, String), String> {
    if !config.levels.iter().any(|l| l == level) {
        let listed = if config.levels.is_empty() { "none".to_string() } else { config.levels.join(", ") };
        return Err(format!("3:{level} is not one of the levels in jin.toml (levels: {listed}). Nothing was created."));
    }
    let tree = Tree::build(&config.levels, &config.zones, &[file.to_string()]);
    let owner = tree.owner(file, level).map_err(|_| {
        let zones: Vec<String> = config.zones.iter().map(|z| format!("{} ({})", z.name, z.paths.join(", "))).collect();
        let above: Vec<&str> = config.levels.iter().filter(|l| tree.tier_of(l) == Some(tree.root().tier)).map(String::as_str).collect();
        format!("3:{file} lies in no zone, and a {level} test belongs to a zone. Put it inside one of the zones ({}), or \
            declare a level above the zones ({}). Nothing was created.", zones.join("; "), above.join(", "))
    })?;
    let placement = if owner.id == ROOT {
        format!("a {level} test belongs to the repository node; it may reach every zone.")
    } else {
        let name = owner.id.trim_start_matches("zone:");
        format!("a {level} test of zone {name} ({}); it stays inside that zone and reads only its code.", owner.paths.join(", "))
    };
    Ok((owner.id.clone(), placement))
}

/// `path`, given from `cwd`, relative to the repository at `top` with `/` separators; None outside it.
fn relative(top: &Path, cwd: &Path, path: &str) -> Option<String> {
    let tops = [top.to_path_buf(), top.canonicalize().unwrap_or_else(|_| top.to_path_buf())];
    let cwds = [cwd.to_path_buf(), cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf())];
    for cwd in &cwds {
        let full = normal(&cwd.join(path));
        for top in &tops {
            if let Ok(rest) = full.strip_prefix(top) {
                let parts: Vec<String> = rest.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
                return (!parts.is_empty()).then(|| parts.join("/"));
            }
        }
    }
    None
}

/// `path` with `.` and `..` resolved by name, the file system not asked.
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}
