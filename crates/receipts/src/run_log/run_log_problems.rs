use std::fs;
use std::path::{Path, PathBuf};

use crate::directory::{directory_root, sorted_entries};

use super::{run_log_line_valid, RunLogProblem};

pub fn run_log_problems(repo_root: &Path) -> Vec<RunLogProblem> {
    sorted_entries(&directory_root(repo_root))
        .into_iter()
        .filter(|folder| folder.is_dir())
        .map(|folder| folder.join("runs.log"))
        .filter(|path| path.exists())
        .flat_map(problems_in)
        .collect()
}

fn problems_in(path: PathBuf) -> Vec<RunLogProblem> {
    let Some(text) = fs::read(&path).ok().and_then(|bytes| String::from_utf8(bytes).ok()) else {
        return vec![RunLogProblem { path, line: 0, text: String::new() }];
    };
    text.lines()
        .enumerate()
        .filter(|(_, line)| !run_log_line_valid(line))
        .map(|(index, line)| RunLogProblem { path: path.clone(), line: index + 1, text: line.to_owned() })
        .collect()
}
