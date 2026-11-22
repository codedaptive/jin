use super::{PackageProblem, ProofError};
use crate::entries::EntriesError;
use crate::key::KeyError;
use crate::signature::SignatureError;

#[test]
fn proof_error_display_and_from() {
    let rows = [
        (ProofError::NoSuchCommit("nope".into()), "no such commit: nope"),
        (ProofError::from(EntriesError::Git("boom".into())), "cannot read the commit: git failed: boom"),
        (
            ProofError::from(KeyError::NotHex("zz".into())),
            "cannot make a check's key: a key part must be non-empty hex, got \"zz\"",
        ),
        (
            ProofError::Package(PackageProblem {
                file: "tensile.toml".into(),
                line: 2,
                col: 6,
                why: "no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also"
                    .into(),
            }),
            "cannot resolve a check's package cover: no Cargo.toml git sees has a package named `gone`: name the paths \
             in covers, or add them with also",
        ),
        (
            ProofError::from(SignatureError::Read(EntriesError::Git("no ref".into()))),
            "cannot read the trusted keys: git failed: no ref",
        ),
        (
            ProofError::from(SignatureError::KeyFile { line: 3, why: "bad".into() }),
            "cannot read the trusted keys: validation/tensile.pub line 3 is not a public key: bad",
        ),
    ];
    for (error, text) in rows {
        assert_eq!(error.to_string(), text, "{error:?}");
    }
    assert_eq!(ProofError::from(EntriesError::Git("boom".into())), ProofError::Entries(EntriesError::Git("boom".into())));
}
