use crate::parsed_file::ParsedFile;
use crate::read_file::read_receipts::read_receipts;
use crate::value_error::ValueError;
use crate::{CheckFile, Receipts};

fn refused(at: usize, what: &str, fix: &str) -> Result<Receipts, ValueError> {
    Err(ValueError { at, what: what.to_string(), fix: fix.to_string() })
}

#[test]
fn read_receipts_reads_local_or_shared_in_the_top_file_only() {
    let below_what = "`receipts` is set below the top jin.toml";
    let below_fix = "set receipts in the top jin.toml only, and remove it here";
    let value_what = "`receipts` is neither \"local\" nor \"shared\"";
    let value_fix = "write receipts = \"local\" or receipts = \"shared\"";
    let rows: [(&str, &str, Result<Receipts, ValueError>); 7] = [
        ("jin.toml", "", Ok(Receipts::Shared)),
        ("jin.toml", "receipts = \"local\"\n", Ok(Receipts::Local)),
        ("jin.toml", "receipts = \"shared\"\n", Ok(Receipts::Shared)),
        ("kits/a/jin.toml", "receipts = \"local\"\n", refused(0, below_what, below_fix)),
        ("jin.toml", "receipts = \"remote\"\n", refused(11, value_what, value_fix)),
        ("jin.toml", "receipts = 1\n", refused(11, value_what, value_fix)),
        ("x/jin.toml", "receipts = \"local\"\n", refused(0, below_what, below_fix)),
    ];
    for (path, text, expected) in rows {
        let file = CheckFile { path: path.to_string(), text: text.to_string() };
        let root = ParsedFile::new(text).root.unwrap();
        assert_eq!(read_receipts(&file, &root), expected, "{path}: {text}");
    }
}
