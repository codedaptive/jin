use super::{parse_uninstall_args, UninstallArgs, UsageError};

fn parse(words: &[&str]) -> Result<UninstallArgs, UsageError> {
    parse_uninstall_args(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>())
}

#[test]
fn json_is_the_only_flag() {
    assert_eq!(parse(&[]), Ok(UninstallArgs { json: false }));
    assert_eq!(parse(&["--json"]), Ok(UninstallArgs { json: true }));
    let rows = [
        (["-y"], "unknown option -y for ccjin uninstall"),
        (["ccjin"], "unexpected argument ccjin for ccjin uninstall"),
    ];
    for (words, what) in rows {
        let want = UsageError { what: what.to_string(), fix: "ccjin help".to_string() };
        assert_eq!(parse(&words), Err(want), "{words:?}");
    }
}
