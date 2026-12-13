//! Choosing the verb.

use crate::prove::{prove, ProveArgs};

const USAGE: &str = "usage: cjin prove [--record] [--plan] [--json] [--tool-changed --because <reason>] [--base <rev>]
       cjin proven [<commit>] [--json]
       cjin tests-for <file>... [--json]
       cjin forget <test> --because <reason>
       cjin show [--gaps | --findings]
       cjin --version";

/// Runs the verb in `args` and returns its exit code.
pub(crate) fn dispatch(args: &[String]) -> i32 {
    let (verb, rest) = match args.split_first() {
        Some((verb, rest)) => (verb.as_str(), rest),
        None => {
            eprintln!("{USAGE}");
            return 3;
        }
    };
    match verb {
        "prove" => match ProveArgs::parse(rest) {
            Ok(parsed) => prove(&parsed),
            Err(e) if rest.iter().any(|arg| arg == "--json") => super::problem(Default::default(), &format!("3:{e}"), true, true),
            Err(e) => usage(&e),
        },
        "proven" => super::proven::proven(rest),
        "tests-for" => super::tests_for::tests_for(rest),
        "forget" => super::forget::forget(rest),
        "show" => super::show::show(rest),
        "version" | "--version" | "-V" => {
            // The build id comes from CJIN_BUILD at release build time only (spec section 15: test builds embed no
            // repository identification).
            println!("cjin {} ({})", env!("CARGO_PKG_VERSION"), option_env!("CJIN_BUILD").unwrap_or("dev"));
            0
        }
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            0
        }
        other => usage(&format!("unknown verb {other}.")),
    }
}

fn usage(why: &str) -> i32 {
    eprintln!("cjin: {why}\n{USAGE}");
    3
}
