use super::store_mode::store_mode;
use checks::{CheckFile, CheckIndex, Problem};
use receipts::ReceiptsMode;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn top_store_mode(top: &Path) -> io::Result<(ReceiptsMode, Vec<Problem>)> {
    let files = match std::fs::read_to_string(top.join("jin.toml")) {
        Ok(text) => vec![CheckFile { path: "jin.toml".into(), text }],
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let absent = runners::absent_paths(top).map_err(io::Error::other)?;
            if !absent.iter().any(|(path, why)| path == "jin.toml" && *why == runners::Absence::LeftOut) {
                return Ok((ReceiptsMode::Shared, Vec::new()));
            }
            let (files, problems, unchecked) = super::left_out_check_files::left_out_check_files(top, &["jin.toml".into()]);
            if let Some(problem) = problems.into_iter().chain(unchecked).next() {
                return Err(io::Error::other(problem.what));
            }
            files
        }
        Err(e) => return Err(e),
    };
    let index = CheckIndex::new(&files);
    let mut problems = checks::read_checks(&files, &|_| true).problems;
    problems.retain(|p| store_mode(&index, std::slice::from_ref(p)) == ReceiptsMode::NotSettled);
    Ok((store_mode(&index, &problems), problems))
}
