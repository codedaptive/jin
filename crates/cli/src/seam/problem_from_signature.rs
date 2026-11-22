//! problem_from_signature: trusted keys that cannot be read, as a problem in validation/tensile.pub to fix.
use checks::Problem;
use receipts::SignatureError;

/// The ref whose trusted keys a call without `--trust` reads: receipts reads them at main when no ref is named.
pub(crate) const DEFAULT_TRUST_REF: &str = "main";

/// The key file's path, where every trusted-keys problem points.
const KEY_FILE: &str = "validation/tensile.pub";

/// The problem for `error`, the keys read at `trust` (`main` when `None`): a line that is not a key points at that
/// line; keys git cannot read point at line 1 and say how to give the ref a key file or name another ref.
pub(crate) fn problem_from_signature(error: &SignatureError, trust: Option<&str>) -> Problem {
    let reference = trust.unwrap_or(DEFAULT_TRUST_REF);
    let (line, what, fix) = match error {
        SignatureError::KeyFile { line, .. } => (
            *line,
            error.to_string(),
            format!("put one minisign public key per line in {KEY_FILE} at {reference}"),
        ),
        SignatureError::Read(inner) => (
            1,
            format!("cannot read the trusted keys at {reference}, so no signed check can be verified: {inner}"),
            format!("create {reference} holding {KEY_FILE}, or name the trusted ref: --trust <ref>"),
        ),
    };
    Problem { file: KEY_FILE.to_string(), line, col: 1, what, fix }
}
