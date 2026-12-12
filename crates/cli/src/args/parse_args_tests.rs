use super::{
    parse_args, ChecksArgs, CleanArgs, Command, InitArgs, InstallArgs, ProvenArgs, ReproduceArgs, RunArgs, ShowArgs,
    StatusArgs, UninstallArgs, UsageError,
};

fn parse(words: &[&str]) -> Result<Command, UsageError> {
    parse_args(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>())
}

fn usage(what: &str, fix: &str) -> Result<Command, UsageError> {
    Err(UsageError { what: what.to_string(), fix: fix.to_string() })
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn wo_cli_67_parse_args_stats() {
    let expected = super::StatsArgs { since_ms: Some(86_400_000), json: false };
    assert_eq!(parse(&["stats", "--since", "1d"]), Ok(Command::Stats(expected)));
}

#[test]
fn empty_args_ask_for_a_verb() {
    assert_eq!(parse(&[]), usage("no verb", "ccjin help"));
}

#[test]
fn help_forms_give_help() {
    for words in [
        &["help"][..],
        &["--help"],
        &["-h"],
        &["init", "--help"],
        &["init", "-h"],
        &["init", "--json", "--help"],
        &["run", "--level", "unit", "-h"],
        &["status", "some-check", "--help"],
        &["bogus", "--help"],
    ] {
        assert_eq!(parse(words), Ok(Command::Help), "{words:?}");
    }
    for (words, json, command) in [
        (&["run", "--", "cargo", "--help"][..], false, ["cargo", "--help"]),
        (&["run", "--json", "--", "cargo", "-h"], true, ["cargo", "-h"]),
    ] {
        let expected = RunArgs { json, adhoc: Some(strings(&command)), ..RunArgs::default() };
        assert_eq!(parse(words), Ok(Command::Run(expected)), "{words:?}");
    }
}

#[test]
fn version_forms_give_version() {
    for form in ["--version", "-V"] {
        assert_eq!(parse(&[form]), Ok(Command::Version), "{form}");
    }
}

#[test]
fn bare_run_selects_everything_with_no_options() {
    assert_eq!(parse(&["run"]), Ok(Command::Run(RunArgs::default())));
}

#[test]
fn run_takes_every_flag_and_selectors() {
    let expected = RunArgs {
        selectors: strings(&["unit", "crates/cli"]),
        adhoc: None,
        json: true,
        failed: true,
        fresh: true,
        sealed: true,
        live: true,
        level: Some("fast".to_string()),
        anywhere: false,
        flaky_ok: false,
    };
    let line = ["run", "unit", "--json", "--failed", "--fresh", "--sealed", "--live", "--level", "fast", "crates/cli"];
    assert_eq!(parse(&line), Ok(Command::Run(expected)));
}

#[test]
fn run_level_with_equals() {
    let expected = RunArgs { level: Some("slow".to_string()), ..RunArgs::default() };
    assert_eq!(parse(&["run", "--level=slow"]), Ok(Command::Run(expected)));
}

#[test]
fn run_double_dash_takes_the_rest_as_the_command() {
    let expected = RunArgs {
        json: true,
        adhoc: Some(strings(&["cargo", "test", "--json", "--", "-q"])),
        ..RunArgs::default()
    };
    assert_eq!(parse(&["run", "--json", "--", "cargo", "test", "--json", "--", "-q"]), Ok(Command::Run(expected)));
}

#[test]
fn run_double_dash_without_a_command_is_refused() {
    assert_eq!(parse(&["run", "--"]), usage("ccjin run -- needs a command", "ccjin run -- <command>"));
}

#[test]
fn run_selectors_and_double_dash_are_refused() {
    let expected = usage("a check and -- <command> cannot be combined", "ccjin run <check>, or ccjin run -- <command>");
    assert_eq!(parse(&["run", "unit", "--", "make", "test"]), expected);
}

#[test]
fn level_without_a_value_is_refused() {
    let run = usage("--level needs a value", "ccjin run --level <label>");
    assert_eq!(parse(&["run", "--level"]), run);
    assert_eq!(parse(&["run", "--level="]), run);
    assert_eq!(parse(&["run", "--level", "--json"]), run);
    assert_eq!(parse(&["status", "--level"]), usage("--level needs a value", "ccjin status --level <label>"));
}

#[test]
fn status_takes_json_level_and_selectors() {
    let expected = StatusArgs {
        selectors: strings(&["unit", "docs"]),
        json: true,
        level: Some("fast".to_string()),
        ..StatusArgs::default()
    };
    assert_eq!(parse(&["status", "unit", "--json", "--level", "fast", "docs"]), Ok(Command::Status(expected)));
    let equals = StatusArgs { level: Some("fast".to_string()), ..StatusArgs::default() };
    assert_eq!(parse(&["status", "--level=fast"]), Ok(Command::Status(equals)));
}

#[test]
fn status_refuses_run_only_flags() {
    assert_eq!(parse(&["status", "--fresh"]), usage("unknown option --fresh for ccjin status", "ccjin help"));
}

#[test]
fn proven_takes_one_commit_and_its_flags() {
    let expected = ProvenArgs { commit: "abc123".to_string(), json: true, sealed: true, ..ProvenArgs::default() };
    assert_eq!(parse(&["proven", "--json", "abc123", "--sealed"]), Ok(Command::Proven(expected)));
}

#[test]
fn proven_with_no_commit_is_refused() {
    assert_eq!(parse(&["proven"]), usage("ccjin proven needs a commit", "ccjin proven HEAD"));
    assert_eq!(parse(&["proven", "--json"]), usage("ccjin proven needs a commit", "ccjin proven HEAD"));
}

#[test]
fn proven_with_two_commits_is_refused() {
    assert_eq!(parse(&["proven", "HEAD", "main"]), usage("ccjin proven takes one commit", "ccjin proven <commit>"));
}

#[test]
fn show_routes_to_show_with_its_receipt_id() {
    let expected = ShowArgs { target: "8b21d04c7e11a3f2".to_string(), log: false, json: false, tests: false, anywhere: false };
    assert_eq!(parse(&["show", "8b21d04c7e11a3f2"]), Ok(Command::Show(expected)));
}

#[test]
fn checks_takes_json() {
    assert_eq!(parse(&["checks"]), Ok(Command::Checks(ChecksArgs { json: false })));
    assert_eq!(parse(&["checks", "--json"]), Ok(Command::Checks(ChecksArgs { json: true })));
}

#[test]
fn checks_with_an_extra_word_is_refused() {
    assert_eq!(parse(&["checks", "unit"]), usage("ccjin checks takes no argument", "ccjin checks"));
    assert_eq!(parse(&["checks", "--level", "x"]), usage("unknown option --level for ccjin checks", "ccjin help"));
}

#[test]
fn options_not_in_this_build_are_refused_by_name_on_every_verb() {
    let every_verb = ["--reach", "--only", "--reach-ok"];
    let run_and_checks = ["--max-age"];
    for verb in ["run", "status", "proven", "checks"] {
        let only_here = if matches!(verb, "run" | "checks") { &run_and_checks[..] } else { &[] };
        for &option in every_verb.iter().chain(only_here) {
            let what = format!("{option} is not in this build of ccjin");
            let fix = format!("run without {option}");
            assert_eq!(parse(&[verb, option]), usage(&what, &fix), "{verb} {option}");
        }
    }
}

#[test]
fn an_option_not_in_this_build_with_equals_is_named_without_its_value() {
    assert_eq!(
        parse(&["run", "--reach=main"]),
        usage("--reach is not in this build of ccjin", "run without --reach")
    );
}

#[test]
fn install_and_uninstall_route_to_their_parsers() {
    let install = InstallArgs { yes: true, json: true, ..InstallArgs::default() };
    assert_eq!(parse(&["install", "-y", "--json"]), Ok(Command::Install(install)));
    assert_eq!(parse(&["uninstall", "--json"]), Ok(Command::Uninstall(UninstallArgs { json: true })));
}

#[test]
fn clean_routes_to_its_parser() {
    let expected = CleanArgs { older_than_ms: None, json: true };
    assert_eq!(parse(&["clean", "--json"]), Ok(Command::Clean(expected)));
}

#[test]
fn reproduce_routes_to_reproduce_with_its_receipt_id() {
    let expected = ReproduceArgs { receipt: Some("8b21d04c".to_string()), ..ReproduceArgs::default() };
    assert_eq!(parse(&["reproduce", "8b21d04c"]), Ok(Command::Reproduce(expected)));
}

#[test]
fn init_routes_to_its_parser() {
    assert_eq!(parse(&["init", "--json"]), Ok(Command::Init(InitArgs { json: true, no_learn: false })));
}

#[test]
fn unknown_option_names_the_option_and_verb() {
    assert_eq!(parse(&["run", "--quick"]), usage("unknown option --quick for ccjin run", "ccjin help"));
    assert_eq!(parse(&["proven", "HEAD", "-x"]), usage("unknown option -x for ccjin proven", "ccjin help"));
}

#[test]
fn unknown_verb_is_refused() {
    assert_eq!(parse(&["prove"]), usage("unknown verb prove", "ccjin help"));
}
