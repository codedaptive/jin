use std::collections::HashSet;
use std::path::Path;

use checks::{is_never_covered, Check};
use receipts::CoverEntry;

use super::command_input::CommandInput;
use super::normalise;
use crate::run::check_folder;

pub(crate) fn command_input_words(
    check: &Check,
    repo_root: &Path,
    entries: &[CoverEntry],
    probe: &dyn Fn(&Path) -> Option<bool>,
) -> Vec<CommandInput> {
    let shell = matches!(
        check.run.first().and_then(|program| Path::new(program).file_name()).and_then(|name| name.to_str()),
        Some("sh" | "bash" | "zsh" | "dash" | "ksh" | "mksh" | "ash" | "fish")
    );
    let folder = check_folder(check, repo_root);
    let root = normalise(repo_root);
    let mut seen = HashSet::new();
    check.run.windows(2).filter_map(|pair| {
        if shell && command_option(&pair[0]) {
            return None;
        }
        let full = normalise(&folder.join(&pair[1]));
        if !seen.insert(full.clone()) {
            return None;
        }
        classify(&pair[1], &full, probe(&full)?, &root, entries, check.results.as_deref())
    }).collect()
}

fn command_option(word: &str) -> bool {
    word.strip_prefix('-').is_some_and(|letters| letters.contains('c') && letters.bytes().all(|b| b.is_ascii_alphabetic()))
}

fn classify(
    word: &str,
    full: &Path,
    directory: bool,
    root: &Path,
    entries: &[CoverEntry],
    results: Option<&str>,
) -> Option<CommandInput> {
    if let Ok(relative) = full.strip_prefix(root) {
        let rel = relative.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/");
        if is_never_covered(&rel) || results == Some(&rel) {
            return None;
        }
        if directory {
            if rel.is_empty() {
                return Some(CommandInput::Covered(".".into()));
            }
            let prefix = format!("{rel}/");
            return entries.iter().any(|entry| entry.path.starts_with(&prefix)).then_some(CommandInput::Covered(rel));
        }
        if entries.iter().any(|entry| entry.path == rel) {
            return Some(CommandInput::Covered(rel));
        }
    }
    (!directory).then(|| CommandInput::Outside { entry: word.into(), full: full.into() })
}
