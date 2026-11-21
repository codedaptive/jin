use super::{
    parse_checks::parse_checks, parse_proven::parse_proven, parse_run::parse_run, parse_show::parse_show,
    parse_status::parse_status, Command, UsageError,
};

/// Verbs spec s6 gives `tn` that milestone 1 does not build; refused by name, as the options are.
const NOT_IN_THIS_BUILD: [&str; 5] = ["reproduce", "init", "clean", "install", "uninstall"];

/// The command line, without the program name, as the `Command` it asks for.
pub fn parse_args(args: &[String]) -> Result<Command, UsageError> {
    let Some((verb, rest)) = args.split_first() else {
        return Err(UsageError { what: "no verb".to_string(), fix: "tn help".to_string() });
    };
    match verb.as_str() {
        "help" | "--help" | "-h" => Ok(Command::Help),
        "--version" | "-V" => Ok(Command::Version),
        "run" => parse_run(rest).map(Command::Run),
        "status" => parse_status(rest).map(Command::Status),
        "proven" => parse_proven(rest).map(Command::Proven),
        "show" => parse_show(rest).map(Command::Show),
        "checks" => parse_checks(rest).map(Command::Checks),
        v if NOT_IN_THIS_BUILD.contains(&v) => Err(UsageError {
            what: format!("tn {v} is not in this build"),
            fix: "tn help".to_string(),
        }),
        v => Err(UsageError { what: format!("unknown verb {v}"), fix: "tn help".to_string() }),
    }
}
