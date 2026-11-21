use super::show_fixture::show_fixture;
use super::{verb_show, Answer};
use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::CheckReport;
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;

/// A seam whose show answers with a fixed result; the other verbs are not asked here.
struct Fake(Result<Option<Shown>, SeamError>);

impl Proving for Fake {
    fn checks(&self, _: &Path) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn status(&self, _: &Path, _: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn proven(&self, _: &Path, _: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
        unreachable!()
    }
    fn show(&self, _: &Path, _: &ShowArgs) -> Result<Option<Shown>, SeamError> {
        self.0.clone()
    }
    fn run(&self, _: &Path, _: &RunArgs) -> Result<RunOutcome, SeamError> {
        unreachable!()
    }
}

/// The fixture's proven receipt, from this machine's store, with `log` as the log the seam found.
fn found(log: Option<&str>) -> Result<Option<Shown>, SeamError> {
    Ok(Some(Shown { receipt: show_fixture(true), shared: false, log: log.map(|l| l.as_bytes().to_vec()) }))
}

/// The proven fixture's facts as `show_plain` writes them (store only).
const FACTS: &str = concat!(
    "receipt  0123456789abcdef  in this machine's store only\n",
    "check    search-unit  test\n",
    "verdict  proven\n",
    "code     c0de  commit none  clean unknown  sealed  changed during the run\n",
    "covers   whole\n",
    "platform macos-arm64  machine m-1a2b\n",
    "tools    none\n",
    "tests    3 passed, 0 failed, 1 skipped\n",
    "log      0 characters\n",
);

/// The proven fixture's members as `show_json` writes them (store only), between `verb` and the verb's own.
const MEMBERS: &str = concat!(
    r#""receipt":"0123456789abcdef","shared":false,"check":{"id":"search-unit","kind":"test","level":null},"#,
    r#""verdict":"proven","reason":"","exit_code":null,"#,
    r#""code":{"before":"c0de","after":"beef","commit":null,"clean":null,"sealed":true,"cover":"whole","paths":[]},"#,
    r#""command":null,"platform":"macos-arm64","machine":"m-1a2b","tools":{},"#,
    r#""tests":{"passed":3,"failed":0,"skipped":1,"failures":[],"gone":[]},"log":{"chars":0}"#,
);

const GONE: &str = "tn: the log of receipt 0123456789abcdef is not on this machine: a log stays in the store of the \
                    machine that ran the check\n";

/// One row: its name, what the seam answers, `--log`, `--json`, the exit code and stdout expected.
type Row = (&'static str, Result<Option<Shown>, SeamError>, bool, bool, u8, String);

#[test]
fn verb_show_answers_each_outcome_of_the_seam() {
    let rows: Vec<Row> = vec![
        (
            "git missing",
            Err(SeamError::NotAvailable { tool: "git".into() }),
            false,
            false,
            3,
            "tn: show cannot finish: git is not installed\nnext: install git\n".into(),
        ),
        (
            "no such receipt",
            Ok(None),
            false,
            false,
            2,
            "tn: no receipt 0123456789abcdef in validation/tensile/ or the store\n\
             next: tn status names each check's receipt\n"
                .into(),
        ),
        (
            "no such receipt, json",
            Ok(None),
            false,
            true,
            2,
            "{\"verb\":\"show\",\"error\":\"no receipt 0123456789abcdef\",\"exit\":2,\
             \"next\":\"tn status names each check's receipt\"}\n"
                .into(),
        ),
        (
            "facts",
            found(None),
            false,
            false,
            0,
            format!("{FACTS}next: the whole output: tn show 0123456789abcdef --log\n"),
        ),
        (
            "facts, json",
            found(None),
            false,
            true,
            0,
            format!(
                "{{\"verb\":\"show\",{MEMBERS},\"exit\":0,\
                 \"next\":\"the whole output: tn show 0123456789abcdef --log\"}}\n"
            ),
        ),
        (
            "log without a last newline",
            found(Some("running 1 test\ntest result: ok")),
            true,
            false,
            0,
            "running 1 test\ntest result: ok\nnext: the receipt's facts: tn show 0123456789abcdef\n".into(),
        ),
        (
            "log ending in a newline",
            found(Some("test result: ok\n")),
            true,
            false,
            0,
            "test result: ok\nnext: the receipt's facts: tn show 0123456789abcdef\n".into(),
        ),
        (
            "log, json",
            found(Some("test result: ok")),
            true,
            true,
            0,
            format!(
                "{{\"verb\":\"show\",{MEMBERS},\"log_text\":\"test result: ok\",\"exit\":0,\
                 \"next\":\"the receipt's facts: tn show 0123456789abcdef\"}}\n"
            ),
        ),
        (
            "log not on this machine",
            found(None),
            true,
            false,
            0,
            format!("{GONE}next: run it here to keep its log: tn run search-unit --fresh\n"),
        ),
        (
            "log not on this machine, json",
            found(None),
            true,
            true,
            0,
            format!(
                "{{\"verb\":\"show\",{MEMBERS},\"log_text\":null,\"exit\":0,\
                 \"next\":\"run it here to keep its log: tn run search-unit --fresh\"}}\n"
            ),
        ),
    ];
    for (name, seam, log, json, code, stdout) in rows {
        let args = ShowArgs { receipt: "0123456789abcdef".into(), log, json };
        let expected = Answer { stdout, code, ..Answer::default() };
        assert_eq!(verb_show(&args, &Fake(seam), Path::new("/r")), expected, "row: {name}");
    }
}
