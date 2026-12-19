use crate::RootManifest;
use std::{path::Path, process::Command};

pub fn find_root_manifest(top: &Path, root: &str, manifest: &str) -> RootManifest {
    let root = if root == "." { "" } else { root };
    let path = cjin_cases::path_join(root, manifest);
    if top.join(&path).is_file() {
        return RootManifest::Present;
    }
    let folder = if root.is_empty() { "." } else { root };
    let mut git = Command::new("git");
    git.current_dir(top).args(["--literal-pathspecs", "ls-files", "-t", "-z", "--", folder]);
    let listed = match crate::run_bounded(&mut git).and_then(|end| end.output("git ls-files", "git")) {
        Ok(listed) => listed,
        Err(error) => return git_fault(error),
    };
    let lines: Vec<&str> = listed.split('\0').filter(|line| !line.is_empty()).collect();
    let tracked = lines.iter().find(|line| line.get(2..) == Some(path.as_str()));
    let left_out = match tracked {
        Some(line) => line.starts_with("S "),
        None => !lines.is_empty() && lines.iter().all(|line| line.starts_with("S ")),
    };
    if left_out {
        return RootManifest::LeftOut(path);
    }
    let root = if root.is_empty() { "." } else { root };
    RootManifest::Missing(format!(
        "4:The root {root} holds no {manifest}.\n\
         tool fault: no-package; slower path: the {manifest} added at {root}, or {root} taken out of the runner's roots in jin.toml"
    ))
}

fn git_fault(error: String) -> RootManifest {
    if error.starts_with("4:") || crate::at_bound(&error) || crate::ended_by_stop(&error) {
        return RootManifest::Missing(error);
    }
    RootManifest::Missing(format!(
        "4:{error}\n\
         tool fault: git; slower path: the same command once git answers"
    ))
}
