use std::path::Path;

use checks::Check;
use procio::Cmd;

use super::check_folder::check_folder;
use super::narrowed_words::narrowed_words;
use super::reader::Reader;
use super::reader_for::reader_for;

pub(crate) fn run_command(check: &Check, repo_root: &Path, names: &[String]) -> Cmd {
    let narrowed = narrowed_words(check, names).unwrap_or_else(|| check.run.clone());
    let words = match reader_for(check).ok().and_then(Reader::report_command) {
        Some(report) => report(&narrowed),
        None => narrowed,
    };
    Cmd {
        args: words.iter().skip(1).map(Into::into).collect(),
        cwd: Some(check_folder(check, repo_root)),
        env: check.env.iter().map(|(name, value)| (name.into(), value.into())).collect(),
        ..Cmd::new(words.first().map(String::as_str).unwrap_or(""))
    }
}
