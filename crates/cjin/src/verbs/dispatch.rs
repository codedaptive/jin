//! Choosing the verb.

use crate::prove::{prove, ProveArgs};

const USAGE: &str = "usage: cjin prove --level <word> [--zone <name>] [--plan] [--base <rev>] [--json]
       cjin prove --level <word> --full --because <reason> [--zone <name>] [--json]
       cjin proven --level <word> [--zone <name>] [--json]
       cjin tests-for <file>... [--json]
       cjin forget <test> --because <reason>
       cjin new-test <path> --level <word> [--print]
       cjin init [--undeclared]
       cjin show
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
        "new-test" => super::new_test::new_test(rest),
        "init" => super::init::init(rest),
        "show" => super::show::show(rest),
        "version" | "--version" | "-V" => version(false),
        "help" | "--help" | "-h" => version(true),
        other => usage(&format!("unknown verb {other}.")),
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

fn usage(why: &str) -> i32 {
    eprintln!("cjin: {why}\n{USAGE}");
    3
}
