use super::ProofError;
use crate::entries::EntriesError;
use crate::key::KeyError;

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
            ProofError::Package("check `unit` names package `gone`, which no Cargo.toml declares".into()),
            "cannot resolve a check's package cover: check `unit` names package `gone`, which no Cargo.toml declares",
        ),
    ];
    for (error, text) in rows {
        assert_eq!(error.to_string(), text, "{error:?}");
    }
    assert_eq!(ProofError::from(EntriesError::Git("boom".into())), ProofError::Entries(EntriesError::Git("boom".into())));
}
