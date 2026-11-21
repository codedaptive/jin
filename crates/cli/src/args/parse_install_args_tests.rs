use super::{parse_install_args, InstallArgs, UsageError};
use crate::install::Harness;

fn parse(words: &[&str]) -> Result<InstallArgs, UsageError> {
    parse_install_args(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>())
}

fn error(what: &str, fix: &str) -> Result<InstallArgs, UsageError> {
    Err(UsageError { what: what.to_string(), fix: fix.to_string() })
}

#[test]
fn each_flag_sets_its_field() {
    assert_eq!(parse(&[]), Ok(InstallArgs::default()));
    assert_eq!(parse(&["--mode", "skill"]), Ok(InstallArgs::default()));
    let words = ["--no-place", "--short-name", "-y", "--json", "--target", "cursor,claude", "--mode", "skill"];
    assert_eq!(
        parse(&[&words[..], &["--location", "local"]].concat()),
        Ok(InstallArgs {
            no_place: true,
            short_name: true,
            targets: Some(vec![Harness::Cursor, Harness::Claude]),
            local: true,
            yes: true,
            json: true,
        })
    );
    let want = vec![Harness::Codex, Harness::Claude, Harness::Cursor];
    assert_eq!(parse(&["--target", "codex,claude,codex,cursor,claude"]).map(|a| a.targets), Ok(Some(want)));
}

#[test]
fn usage_errors_name_the_word_and_the_fix() {
    let target_fix = "tn install --target with claude, codex or cursor, commas between them";
    let rows: [(&[&str], &str, &str); 11] = [
        (&["--target", "claude,vscode"], "unknown harness 'vscode' in --target", target_fix),
        (&["--target", "claude,,codex"], "unknown harness '' in --target", target_fix),
        (&["--target", "Claude"], "unknown harness 'Claude' in --target", target_fix),
        (&["--target"], "--target needs a value", "tn install --target claude,codex,cursor"),
        (&["--mode", "-y"], "--mode needs a value", "tn install --mode skill"),
        (&["--location"], "--location needs a value", "tn install --location local"),
        (&["--mode", "mcp"], "--mode mcp is not supported", "tn install --mode skill"),
        (&["--location", "global"], "--location global is not supported", "tn install --location local"),
        (&["--yes"], "unknown option --yes for tn install", "tn help"),
        (&["claude"], "unexpected argument claude for tn install", "tn help"),
        (&["-y", "x"], "unexpected argument x for tn install", "tn help"),
    ];
    for (words, what, fix) in rows {
        assert_eq!(parse(words), error(what, fix), "{words:?}");
    }
}
