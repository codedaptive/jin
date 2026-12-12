use super::{
    parse_checks::parse_checks, parse_clean::parse_clean, parse_init::parse_init, parse_install_args,
    parse_learn::parse_learn, parse_proven::parse_proven, parse_reproduce::parse_reproduce, parse_run::parse_run,
    parse_show::parse_show, parse_stats::parse_stats, parse_status::parse_status, parse_uninstall_args, Command,
    UsageError,
};

pub fn parse_args(args: &[String]) -> Result<Command, UsageError> {
    let Some((verb, rest)) = args.split_first() else {
        return Err(UsageError { what: "no verb".to_string(), fix: "ccjin help".to_string() });
    };
    if args.iter().take_while(|word| *word != "--").any(|word| matches!(word.as_str(), "--help" | "-h")) {
        return Ok(Command::Help);
    }
    match verb.as_str() {
        "help" => Ok(Command::Help),
        "--version" | "-V" => Ok(Command::Version),
        "run" => parse_run(rest).map(Command::Run),
        "status" => parse_status(rest).map(Command::Status),
        "proven" => parse_proven(rest).map(Command::Proven),
        "show" => parse_show(rest).map(Command::Show),
        "reproduce" => parse_reproduce(rest).map(Command::Reproduce),
        "checks" => parse_checks(rest).map(Command::Checks),
        "init" => parse_init(rest).map(Command::Init),
        "learn" => parse_learn(rest).map(Command::Learn),
        "install" => parse_install_args(rest).map(Command::Install),
        "uninstall" => parse_uninstall_args(rest).map(Command::Uninstall),
        "stats" => parse_stats(rest).map(Command::Stats),
        "clean" => parse_clean(rest).map(Command::Clean),
        v => Err(UsageError { what: format!("unknown verb {v}"), fix: "ccjin help".to_string() }),
    }
}
