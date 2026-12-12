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
    let words = ["--no-place", "-y", "--json", "--target", "grok,claude", "--mode", "skill"];
    assert_eq!(
        parse(&[&words[..], &["--location", "local"]].concat()),
        Ok(InstallArgs {
            no_place: true,
            targets: Some(vec![Harness::Grok, Harness::Claude]),
            local: true,
            yes: true,
            json: true,
        })
    );
    let want = vec![Harness::Codex, Harness::Claude, Harness::Grok];
    assert_eq!(parse(&["--target", "codex,claude,codex,grok,claude"]).map(|a| a.targets), Ok(Some(want)));
}

#[test]
fn usage_errors_name_the_word_and_the_fix() {
    let target_fix = "ccjin install --target with claude, codex or grok, commas between them";
    let rows: [(&[&str], &str, &str); 13] = [
        (&["--target", "cursor"], "unknown harness 'cursor' in --target", target_fix),
        (&["--target", "claude,vscode"], "unknown harness 'vscode' in --target", target_fix),
        (&["--target", "claude,,codex"], "unknown harness '' in --target", target_fix),
        (&["--target", "Claude"], "unknown harness 'Claude' in --target", target_fix),
        (&["--target"], "--target needs a value", "ccjin install --target claude,codex,grok"),
        (&["--mode", "-y"], "--mode needs a value", "ccjin install --mode skill"),
        (&["--location"], "--location needs a value", "ccjin install --location local"),
        (&["--mode", "mcp"], "--mode mcp is not supported", "ccjin install --mode skill"),
        (&["--location", "global"], "--location global is not supported", "ccjin install --location local"),
        (&["--yes"], "unknown option --yes for ccjin install", "ccjin help"),
        (&["--short-name"], "unknown option --short-name for ccjin install", "ccjin help"),
        (&["claude"], "unexpected argument claude for ccjin install", "ccjin help"),
        (&["-y", "x"], "unexpected argument x for ccjin install", "ccjin help"),
    ];
    for (words, what, fix) in rows {
        assert_eq!(parse(words), error(what, fix), "{words:?}");
    }
}
