use checks::Problem;
use receipts::{EntriesError, SignatureError};

use super::problem_from_signature::problem_from_signature;

fn problem(line: usize, what: &str, fix: &str) -> Problem {
    Problem { file: "validation/tensile.pub".into(), line, col: 1, what: what.into(), fix: fix.into() }
}

#[test]
fn problem_from_signature_points_at_the_key_file_with_its_fix() {
    let key_line = || SignatureError::KeyFile { line: 3, why: "not base64".into() };
    let unreadable = || SignatureError::Read(EntriesError::Git("bad revision 'nosuchref'".into()));
    let rows = [
        (
            "a line that is not a key, trusting main by default",
            key_line(),
            None,
            problem(
                3,
                "validation/tensile.pub line 3 is not a public key: not base64",
                "put one minisign public key per line in validation/tensile.pub at main",
            ),
        ),
        (
            "a line that is not a key, at the named ref",
            key_line(),
            Some("release"),
            problem(
                3,
                "validation/tensile.pub line 3 is not a public key: not base64",
                "put one minisign public key per line in validation/tensile.pub at release",
            ),
        ),
        (
            "keys git cannot read at the named ref",
            unreadable(),
            Some("nosuchref"),
            problem(
                1,
                "cannot read the trusted keys at nosuchref, so no signed check can be verified: git failed: bad \
                 revision 'nosuchref'",
                "create nosuchref holding validation/tensile.pub, or name the trusted ref: --trust <ref>",
            ),
        ),
        (
            "keys git cannot read at main",
            unreadable(),
            None,
            problem(
                1,
                "cannot read the trusted keys at main, so no signed check can be verified: git failed: bad revision \
                 'nosuchref'",
                "create main holding validation/tensile.pub, or name the trusted ref: --trust <ref>",
            ),
        ),
    ];
    for (name, error, trust, expected) in rows {
        assert_eq!(problem_from_signature(&error, trust), expected, "{name}");
    }
}
