use crate::tool_fault::tool_fault;
use super::help::{asks, help, USAGE};
use crate::prove::{prove, ProveArgs};

pub(crate) fn dispatch(args: &[String]) -> i32 {
    super::held_open_said::held_open_said(
        || run_verb(args),
        cjin_runner::take_held_open_line,
        &mut |line: &str| eprintln!("cjin: {line}"),
    )
}

fn run_verb(args: &[String]) -> i32 {
    let (verb, rest) = match args.split_first() {
        Some((verb, rest)) => (verb.as_str(), rest),
        None => return usage("a verb is required.", "cjin --help"),
    };
    if asks(rest) {
        if let Some(text) = help(verb) {
            println!("{text}");
            return 0;
        }
    }
    match verb {
        "prove" => match ProveArgs::parse(rest) {
            Ok(parsed) => prove(&parsed),
            Err(e) if rest.iter().any(|arg| arg == "--json") => super::problem(Default::default(), &tool_fault("usage", "cjin prove --help", &e), true, true),
            Err(e) => usage(&e, "cjin prove --help"),
        },
        "proven" => super::proven::proven(rest),
        "tests-for" => super::tests_for::tests_for(rest),
        "forget" => super::forget::forget(rest),
        "new-test" => super::new_test::new_test(rest),
        "init" => super::init::init(rest),
        "show" => super::show::show(rest),
        "version" | "--version" | "-V" => version(false),
        "help" | "--help" | "-h" => version(true),
        other => usage(&format!("unknown verb {other}."), "cjin --help"),
    }
}

/// Print Cargo's version and the release build ID, followed by usage for help requests.
fn version(with_usage: bool) -> i32 {
    println!("cjin {} ({})", env!("CARGO_PKG_VERSION"), option_env!("CJIN_BUILD").unwrap_or("dev"));
    if with_usage {
        println!("{USAGE}");
    }
    0
}

fn usage(why: &str, help: &str) -> i32 {
    super::command_error(&tool_fault("usage", help, &format!("{why}\n{USAGE}")), false)
}
