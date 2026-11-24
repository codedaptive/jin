use crate::receipt::CodePart;

/// Whether the run recorded in `code` ran on the commit's covered code, the hash `commit_code` the caller
/// computes: true only when the code before and after the run both hash to it. `clean` is not read. This is the
/// hash-only answer a reproduce at another commit needs (spec s14).
pub fn ran_on_commit_code(code: &CodePart, commit_code: &str) -> bool {
    code.before == commit_code && code.after == commit_code
}
