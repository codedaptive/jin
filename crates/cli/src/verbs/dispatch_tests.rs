use super::{dispatch, help_text};
use crate::args::{parse_args, ChecksArgs, ClaimArg, CleanArgs, Command, InitArgs, ProvenArgs, ReproduceArgs, RunArgs, ShowArgs, StatusArgs};
use crate::build_id::this_build;
use crate::report::{CheckReport, ReproduceReport};
use crate::seam::{InitOutcome, Proving, RunOutcome, SeamError, Shown};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// A seam whose every method fails naming itself as a missing tool, so an answer shows which method a verb reached.
#[derive(Default)]
struct Named {
    reproduced: RefCell<Option<ReproduceArgs>>,
}

fn missing(tool: &str) -> SeamError {
    SeamError::NotAvailable { tool: tool.into() }
}

impl Proving for Named {
    fn checks_reply(&self, _: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
        Err(missing("checks-method"))
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(missing("status-method"))
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        Err(missing("proven-method"))
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        Err(missing("show-method"))
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        Err(missing("run-method"))
    }
    fn init_with(&self, _: &Path, _: &InitArgs) -> Result<InitOutcome, SeamError> {
        Err(missing("init-method"))
    }
    fn clean(&self, _: &Path, _: u64) -> Result<receipts::Swept, SeamError> {
        Err(missing("clean-method"))
    }
    fn reproduce(&self, _: &Path, args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
        *self.reproduced.borrow_mut() = Some(args.clone());
        Err(missing("reproduce-method"))
    }
}

#[test]
fn dispatch_reproduce_passes_state_cargo_home_without_changing_options() {
    let forms = [
        (vec!["reproduce", "8b21d04c", "--at", "c0ffee12", "--tolerance", "60%", "--json"], ReproduceArgs {
            receipt: Some("8b21d04c".into()), at: Some("c0ffee12".into()), tolerance: Some(0.6), json: true,
            ..ReproduceArgs::default()
        }),
        (vec!["reproduce", "--check", "speed", "--at", "HEAD", "--claim", "speed=100"], ReproduceArgs {
            check: Some("speed".into()), at: Some("HEAD".into()),
            claim: Some(ClaimArg { name: "speed".into(), value: 100.0, unit: None }),
            ..ReproduceArgs::default()
        }),
    ];
    let mut failed = Vec::new();
    for (words, parsed) in forms {
        for (state, cargo_home) in [(Some(Path::new("/state")), Some(PathBuf::from("/state/cargo-home"))), (None, None)] {
            let row = format!("{words:?}, state={state:?}");
            let result = std::panic::catch_unwind(|| {
                let cmd = parse_args(&words.iter().map(|word| word.to_string()).collect::<Vec<_>>()).unwrap();
                assert_eq!(cmd, Command::Reproduce(parsed.clone()), "{row}: parsing");
                let Command::Reproduce(ref args) = cmd else { panic!("{row}: not reproduce") };
                assert_eq!(args.cargo_home, None, "{row}: parsed cargo home");
                let world = Named::default();
                dispatch(&cmd, &world, Path::new("/repo"), state, None, 0);
                let expected = ReproduceArgs { cargo_home: cargo_home.clone(), ..parsed.clone() };
                assert_eq!(*world.reproduced.borrow(), Some(expected), "{row}: dispatched arguments");
            });
            if result.is_err() { failed.push(row); }
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn help_prints_the_help_and_exits_0() {
    let a = dispatch(&Command::Help, &Named::default(), Path::new("/r"), None, None, 0);
    assert_eq!((a.stdout.as_str(), a.code), (help_text(), 0));
}

#[test]
fn version_is_one_line_naming_ccjin() {
    let a = dispatch(&Command::Version, &Named::default(), Path::new("/r"), None, None, 0);
    assert_eq!(a.code, 0);
    assert_eq!(a.stdout, format!("ccjin {} (build {})\n", env!("CARGO_PKG_VERSION"), this_build()));
}

#[test]
fn each_verb_reaches_its_own_seam_method() {
    let stats = dispatch(&Command::Stats(Default::default()), &Named::default(), Path::new("/r"), None, None, 0);
    assert_eq!(stats.code, 0);
    assert_eq!(stats.stdout, "no record of ccjin run on this machine yet: each ccjin run adds one line to runs.jsonl, unless stats = false in ~/.config/ccjin/config.toml\nnext: ccjin run\n");
    let cases = [
        (Command::Run(RunArgs::default()), "ccjin: run cannot finish: run-method is not installed\n"),
        (Command::Status(StatusArgs::default()), "ccjin: status cannot finish: status-method is not installed\n"),
        (
            Command::Proven(ProvenArgs { commit: "HEAD".into(), ..Default::default() }),
            "ccjin: proven cannot finish: proven-method is not installed\n",
        ),
        (Command::Checks(ChecksArgs::default()), "ccjin: checks cannot finish: checks-method is not installed\n"),
        (Command::Show(ShowArgs::default()), "ccjin: show cannot finish: show-method is not installed\n"),
        (Command::Init(InitArgs::default()), "ccjin: init cannot finish: init-method is not installed\n"),
        (Command::Clean(CleanArgs::default()), "ccjin: clean cannot finish: clean-method is not installed\n"),
    ];
    for (cmd, start) in cases {
        let a = dispatch(&cmd, &Named::default(), Path::new("/r"), None, None, 0);
        assert_eq!(a.code, 3);
        assert!(a.stdout.starts_with(start), "{cmd:?}: {}", a.stdout);
    }
}
