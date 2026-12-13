//! `cjin`: Jin 2.0's command line. Each verb opens the repository's database, does its work and exits with the
//! spec's code (section 11): 0 proven, 1 a test failed, errored or is disputed, 3 refused, 4 Jin cannot run,
//! 5 work remains.

mod config;
mod context;
mod discover;
mod prove;
mod repo;
mod rows;
mod run;
mod store;
mod verbs;
mod watch;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = verbs::dispatch(&args);
    std::process::exit(code);
}
