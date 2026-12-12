use super::signature_problems::signature_problems;
use receipts::{sign, Receipt, ReceiptHead};
use std::path::Path;

#[test]
fn signature_problems_identifies_each_invalid_receipt() {
    let top = Path::new("/repo");
    let id = "0123456789abcdef";
    for (case, build, signature, count) in [
        ("valid", Some("b1"), Some(sign(id, "b1")), 0),
        ("no signature", Some("b1"), None, 1),
        ("no build", None, Some(sign(id, "b1")), 1),
        ("zeroed", Some("b1"), Some("0".repeat(64)), 1),
        ("wrong build", Some("b1"), Some(sign(id, "other-build")), 1),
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
        assert_eq!(problems.len(), count, "{case}");
        for problem in problems {
            assert_eq!(problem.file, "validation/jin/demo/0123456789abcdef.json", "{case}");
            assert_eq!((problem.line, problem.col), (1, 1), "{case}");
            assert!(problem.what.contains("signature"), "{case}");
        }
    }
}
