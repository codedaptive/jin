use toml::de::DeTable;

use crate::read_platforms::read_platforms;
use crate::value_error::ValueError;

fn error(at: usize, what: &str, fix: &str) -> ValueError {
    ValueError { at, what: what.to_string(), fix: fix.to_string() }
}

const ANY: &str = "write <os>-<arch>, such as macos-arm64 or linux-x86_64";

#[test]
fn read_platforms_keeps_the_good_entries_and_reports_each_bad_one() {
    let cases: Vec<(&str, Vec<&str>, Vec<ValueError>)> = vec![
        ("", vec![], vec![]),
        ("platforms = [\"macos-arm64\", \"linux-x86_64\"]", vec!["macos-arm64", "linux-x86_64"], vec![]),
        (
            "platforms = \"macos-arm64\"",
            vec![],
            vec![error(12, "`platforms` is not a list of strings", "write platforms = [\"...\"]")],
        ),
        ("platforms = [1]", vec![], vec![error(13, "an item of `platforms` is not a string", "write it in quotes")]),
        (
            "platforms = [\"macos-aarch64\", \"linux-x86_64\", \"mac-arm64\", \"linux\", \"linux-pdp11\"]",
            vec!["linux-x86_64"],
            vec![
                error(13, "unknown platform `macos-aarch64`", "write macos-arm64"),
                error(46, "unknown platform `mac-arm64`", ANY),
                error(59, "unknown platform `linux`", ANY),
                error(68, "unknown platform `linux-pdp11`", ANY),
            ],
        ),
    ];
    for (text, kept, errors) in cases {
        let doc = DeTable::parse(text).unwrap();
        let mut found = Vec::new();
        let got = read_platforms(doc.get_ref(), &mut found);
        assert_eq!((got, found), (kept.iter().map(|s| s.to_string()).collect(), errors), "{text}");
    }
}
