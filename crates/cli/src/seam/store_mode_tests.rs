use super::store_mode::store_mode;
use checks::{CheckFile, CheckIndex};
use receipts::ReceiptsMode::{Local, NotSettled, Shared};

#[test]
fn store_mode_uses_only_the_top_receipts_setting_and_its_problems() {
    let local = Local { ccjin: env!("CARGO_PKG_VERSION").to_owned() };
    for (path, text, expected) in [
        ("jin.toml", "", Shared),
        ("jin.toml", "receipts = \"shared\"", Shared),
        ("jin.toml", "receipts = \"local\"", local.clone()),
        ("jin.toml", "receipts = \"nope\"", NotSettled),
        ("x/jin.toml", "receipts = \"local\"", Shared),
        ("jin.toml", "receipts = \"local\"\n[[check]]\nid = 3", local),
    ] {
        let files = [CheckFile { path: path.into(), text: text.into() }];
        let checked = checks::read_checks(&files, &|_| true);
        assert_eq!(store_mode(&CheckIndex::new(&files), &checked.problems), expected, "{path}: {text}");
    }
}
