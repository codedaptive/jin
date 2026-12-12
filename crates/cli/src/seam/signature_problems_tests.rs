use super::signature_problems::signature_problems;
use receipts::{sign, Receipt, ReceiptHead};
use std::path::Path;

#[test]
fn signature_problems_identifies_each_invalid_receipt() {
    let top = Path::new("/repo");
    let id = "0123456789abcdef";
    let mismatch = "its signature does not match its build b1, so it proves nothing";
    for (case, build, signature, what) in [
        ("valid", Some("b1"), Some(sign(id, "b1")), None),
        ("no signature", Some("b1"), None, Some("has no signature, so it proves nothing")),
        ("no build", None, Some(sign(id, "b1")), Some("has no build, so its signature proves nothing")),
        ("zeroed", Some("b1"), Some("0".repeat(64)), Some(mismatch)),
        ("wrong build", Some("b1"), Some(sign(id, "other-build")), Some(mismatch)),
    ] {
        let head = ReceiptHead {
            without_files: Receipt {
                id: id.into(),
                build: build.map(String::from),
                signature,
                ..Default::default()
            },
            folder: top.join("validation/jin/demo"),
            replaces: vec![],
        };
        let problems = signature_problems(top, &[head]);
        let found: Vec<_> =
            problems.iter().map(|p| (p.file.as_str(), p.line, p.col, p.what.as_str())).collect();
        let expected: Vec<_> =
            what.map(|w| ("validation/jin/demo/0123456789abcdef.json", 1, 1, w)).into_iter().collect();
        assert_eq!(found, expected, "{case}");
    }
}
