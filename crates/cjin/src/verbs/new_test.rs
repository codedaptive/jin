use crate::tool_fault::tool_fault;
use super::remaining::remaining;
use crate::context::load_config;
use cjin_cases::JinConfig;
use cjin_nodes::{Tree, ROOT};
use std::path::{Component, Path, PathBuf};

pub(crate) fn new_test(args: &[String]) -> i32 {
    match run(args) {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(e) => super::command_error(&e),
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let usage = |cause: &str| tool_fault("usage", "cjin new-test --help", cause);
    let required = "new-test needs <path> --level <word>, and takes --print.";
    let (mut path, mut level, mut print) = (None, None, false);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--print" => print = true,
            "--level" => level = Some(rest.next().filter(|w| !w.starts_with("--")).ok_or_else(|| usage(required))?.clone()),
            other if other.starts_with("--") => return Err(usage(&format!("new-test does not take {other}. {required}"))),
            other if path.is_none() => path = Some(other.to_string()),
            other => return Err(usage(&format!("new-test takes one path; {other} is a second. {required}"))),
        }
    }
    let (Some(path), Some(level)) = (path, level) else { return Err(usage(required)) };
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = cjin_repo_git::open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    let file = relative(&repo.top, &cwd, &path)
        .ok_or_else(|| usage(&format!("{path} is not inside the repository at {}.", repo.top.display())))?;
    let line = cjin_procedure::declaration_line(&file, &level).ok_or_else(|| {
        tool_fault("internal", "a file named with its language's extension (.rs, .py, .swift, ...)",
            &format!("Jin does not know how a comment is written in {file}."))
    })?;
    if repo.top.join(&file).exists() {
        return Err(tool_fault("file-exists", &format!("the declaration line added to {file} by hand: {line}"),
            &format!("{file} exists. The declaration belongs {}.", cjin_procedure::PLACE)));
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
            .map_err(|e| tool_fault("internal", &format!("create {file} by hand with this line: {line}"), &format!("{file}: {e}; nothing was written.")))?;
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

fn place(config: &JinConfig, file: &str, level: &str) -> Result<(String, String), String> {
    if !config.levels.iter().any(|l| l == level) {
        return Err(crate::context::unknown_level(config, level));
    }
    let tree = Tree::build(&config.levels, &config.zones, &[file.to_string()]);
    let owner = tree.owner(file, level).map_err(|_| {
        let zones: Vec<String> = config.zones.iter().map(|z| format!("{} ({})", z.name, z.paths.join(", "))).collect();
        let above: Vec<&str> = config.levels.iter().filter(|l| tree.tier_of(l) == Some(tree.root().tier)).map(String::as_str).collect();
        tool_fault("no-zone", &format!("a path inside a zone ({}), or {file} added to a zone in jin.toml", zones.join("; ")),
            &format!("{file} lies in no zone, and a {level} test belongs to a zone. Levels above the zones: {}. Nothing was created.", above.join(", ")))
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
