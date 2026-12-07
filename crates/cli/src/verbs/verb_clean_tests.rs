use super::verb_clean;
use crate::args::{CleanArgs, ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::CheckReport;
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;

/// One case: its name, what the seam's `clean` answers, the arguments, the exit code and how the answer ends.
type Row<'a> = (&'a str, Result<Vec<String>, SeamError>, &'a CleanArgs, u8, &'a str);

/// A seam whose `clean` answers `self.0` whatever the age; every other method is unused here.
struct Cleans(Result<Vec<String>, SeamError>);

impl Proving for Cleans {
    fn checks(&self, _: &Path) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        unreachable!()
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        unreachable!()
    }
    fn clean(&self, _: &Path, _: u64) -> Result<Vec<String>, SeamError> {
        self.0.clone()
    }
}

#[test]
fn wo_cli_77b_verb_clean() {
    let two = vec![".jin/logs/0123456789abcdef.log".to_owned(), ".jin/moved-results/1/results.xml".to_owned()];
    let broke = || Err(SeamError::Broke("the store .jin/ cannot be opened: denied".to_owned()));
    let plain = CleanArgs::default();
    let json = CleanArgs { older_than_ms: Some(604_800_000), json: true };
    let rows: Vec<Row> = vec![
        (
            "two removed",
            Ok(two.clone()),
            &plain,
            0,
            "ccjin clean: removed 1 log and 1 moved results file older than 30d; receipts are kept\nnext: ccjin run",
        ),
        (
            "two removed json",
            Ok(two),
            &json,
            0,
            "{\"verb\":\"clean\",\"older_than_ms\":604800000,\"logs\":[\".jin/logs/0123456789abcdef.log\"],\
             \"moved_results\":[\".jin/moved-results/1/results.xml\"],\"exit\":0,\"next\":\"ccjin run\"}",
        ),
        (
            "none",
            Ok(vec![]),
            &plain,
            0,
            "ccjin clean: nothing in the store was older than 30d; receipts are kept\nnext: ccjin run",
        ),
        (
            "none json",
            Ok(vec![]),
            &json,
            0,
            "{\"verb\":\"clean\",\"older_than_ms\":604800000,\"logs\":[],\"moved_results\":[],\"exit\":0,\
             \"next\":\"ccjin run\"}",
        ),
        ("broke", broke(), &plain, 5, "next: the store .jin/ cannot be opened: denied; run ccjin clean again"),
        (
            "broke json",
            broke(),
            &json,
            5,
            "{\"verb\":\"clean\",\"error\":\"broken\",\"reason\":\"the store .jin/ cannot be opened: denied\",\
             \"exit\":5,\"next\":\"the store .jin/ cannot be opened: denied; run ccjin clean again\"}",
        ),
        ("not git", Err(SeamError::NotGitRepo), &plain, 2, "next: run ccjin inside a git repository"),
        (
            "not git json",
            Err(SeamError::NotGitRepo),
            &json,
            2,
            "{\"verb\":\"clean\",\"error\":\"not a git repository\",\"exit\":2,\
             \"next\":\"run ccjin inside a git repository\"}",
        ),
    ];
    for (name, answer, args, code, end) in rows {
        let a = verb_clean(args, &Cleans(answer), Path::new("/r"));
        assert_eq!(a.code, code, "{name}");
        assert!(a.stdout.ends_with(&format!("\n{end}\n")) || a.stdout == format!("{end}\n"), "{name}: {}", a.stdout);
    }
}
