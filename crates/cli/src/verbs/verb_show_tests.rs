use super::show_fixture::show_fixture;
use super::{verb_show, Answer};
use crate::args::{ProvenArgs, RunArgs, ShowArgs, StatusArgs};
use crate::report::CheckReport;
use crate::seam::{Proving, RunOutcome, SeamError, Shown};
use std::path::Path;
use receipts::Verdict;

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
    Ok(Some(Shown { receipt: show_fixture(true), shared: false, log: log.map(|l| l.as_bytes().to_vec()), tests: None, for_check: false, disputed: false, owed: vec![], fresh_age_ms: None, dispute: None, disputed_tests: vec![] }))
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
            "tn: nothing answers for 0123456789abcdef: no receipt has that id, and no receipt answers for a check of that name on its code here\n\
             next: tn status names each check's receipt\n"
                .into(),
        ),
        (
            "no such receipt, json",
            Ok(None),
            false,
            true,
            2,
            "{\"verb\":\"show\",\"error\":\"nothing answers for 0123456789abcdef\",\"exit\":2,\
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
        let args = ShowArgs { target: "0123456789abcdef".into(), log, json, tests: false };
        let expected = Answer { stdout, code, ..Answer::default() };
        assert_eq!(verb_show(&args, &Fake(seam), Path::new("/r")), expected, "row: {name}");
    }

    let verdicts = [
        ("proven", Verdict::Proven, true, false, 0),
        ("failed", Verdict::Failed, true, false, 1),
        ("hung", Verdict::Hung, true, false, 5),
        ("broken", Verdict::Broken, true, false, 5),
        ("not available", Verdict::NotAvailable, true, false, 3),
        ("no tests", Verdict::NoTests, true, false, 4),
        ("disputed", Verdict::Proven, true, true, 5),
        ("failed by id", Verdict::Failed, false, false, 1),
        ("hung by id", Verdict::Hung, false, false, 5),
        ("broken by id", Verdict::Broken, false, false, 5),
        ("not available by id", Verdict::NotAvailable, false, false, 3),
        ("no tests by id", Verdict::NoTests, false, false, 4),
    ];
    for (name, verdict, for_check, disputed, code) in verdicts {
        let mut shown = found(None).unwrap().unwrap();
        shown.receipt.outcome.verdict = verdict;
        shown.for_check = for_check;
        shown.disputed = disputed;
        let target = if for_check { "search-unit" } else { "0123456789abcdef" };
        let args = ShowArgs { target: target.into(), log: false, json: false, tests: false };
        let answer = verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r"));
        assert_eq!(answer.code, code, "{name}");
        if name == "proven" {
            assert_eq!(answer.stdout, format!("{FACTS}next: the whole output: tn show 0123456789abcdef --log\n"));
        }
        let next = if disputed {
            "next: receipts disagree on this code: tn run search-unit --fresh settles it\n"
        } else {
            "next: the whole output: tn show 0123456789abcdef --log\n"
        };
        assert!(answer.stdout.ends_with(next), "{name}: {}", answer.stdout);
    }

    let rows = [
        ("by check json", false, true, false, true, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":false,\"owed\":[],\"exit\":0,\"next\":\"the whole output: tn show 0123456789abcdef --log\"}}\n")),
        ("disputed json", false, true, true, true, 5,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":true,\"owed\":[],\"exit\":5,\"next\":\"receipts disagree on this code: tn run search-unit --fresh settles it\"}}\n")),
        ("missing log by check", true, false, false, true, 0,
         format!("{GONE}next: run it here to keep its log: tn run search-unit --fresh\n")),
        ("missing log by disputed check", true, false, true, true, 5,
         format!("{GONE}next: receipts disagree on this code: tn run search-unit --fresh settles it\n")),
    ];
    for (name, log, json, disputed, for_check, code, stdout) in rows {
        let mut shown = found(None).unwrap().unwrap();
        shown.for_check = for_check;
        shown.disputed = disputed;
        let args = ShowArgs { target: "search-unit".into(), log, json, tests: false };
        assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code, ..Answer::default() }, "{name}");
    }

    // found for a check with platforms owed: one plain line after the facts in the facts view only, an array in
    // JSON; the verdict's code stands
    let rows = [
        ("owed plain", false, None,
         format!("{FACTS}owed     linux-x86_64, freebsd-x86_64\nnext: the whole output: tn show 0123456789abcdef --log\n")),
        ("owed json", true, None,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":false,\"owed\":[\"linux-x86_64\",\"freebsd-x86_64\"],\"exit\":0,\"next\":\"the whole output: tn show 0123456789abcdef --log\"}}\n")),
        ("owed with log", false, Some("test result: ok\n"),
         "test result: ok\nnext: the receipt's facts: tn show 0123456789abcdef\n".to_string()),
    ];
    for (name, json, log, stdout) in rows {
        let mut shown = found(log).unwrap().unwrap();
        shown.for_check = true;
        shown.owed = vec!["linux-x86_64".to_string(), "freebsd-x86_64".to_string()];
        let args = ShowArgs { target: "search-unit".into(), log: log.is_some(), json, tests: false };
        assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code: 0, ..Answer::default() }, "{name}");
    }

    let rows = [
        ("names plain", Some(vec!["t_alpha".to_string(), "t_beta".to_string()]), false, false, 0,
         "t_alpha\nt_beta\none entry per test the tool reports; a loop inside a test is one entry\nnext: the receipt's facts: tn show 0123456789abcdef\n".to_string()),
        ("names by failed check", Some(vec!["t_alpha".to_string()]), false, true, 1,
         "t_alpha\none entry per test the tool reports; a loop inside a test is one entry\nnext: the receipt's facts: tn show 0123456789abcdef\n".to_string()),
        ("names with failure", Some(vec!["t_alpha".to_string(), "t_quiet".to_string()]), false, false, 0,
         "t_alpha\nt_quiet  failed\none entry per test the tool reports; a loop inside a test is one entry\nnext: the receipt's facts: tn show 0123456789abcdef\n".to_string()),
        ("names json", Some(vec!["t_alpha".to_string(), "t_beta".to_string()]), true, false, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"test_names\":[\"t_alpha\",\"t_beta\"],\"tests_note\":\"one entry per test the tool reports; a loop inside a test is one entry\",\"exit\":0,\"next\":\"the receipt's facts: tn show 0123456789abcdef\"}}\n")),
        ("names json by check", Some(vec!["t_alpha".to_string()]), true, true, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":false,\"owed\":[],\"test_names\":[\"t_alpha\"],\"tests_note\":\"one entry per test the tool reports; a loop inside a test is one entry\",\"exit\":0,\"next\":\"the receipt's facts: tn show 0123456789abcdef\"}}\n")),
        ("names unavailable by check", None, false, true, 1,
         "tn: the names of receipt 0123456789abcdef's tests are not here: they are kept in validation/tensile/ with a shared receipt\nnext: run it here to list them: tn run search-unit --fresh\n".to_string()),
        ("names unavailable json", None, true, false, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"test_names\":null,\"tests_note\":\"one entry per test the tool reports; a loop inside a test is one entry\",\"exit\":0,\"next\":\"run it here to list them: tn run search-unit --fresh\"}}\n")),
    ];
    for (name, tests, json, for_check, code, stdout) in rows {
        let mut shown = found(None).unwrap().unwrap();
        shown.tests = tests;
        if name == "names with failure" { shown.receipt.tests.failures = show_fixture(false).tests.failures; }
        shown.for_check = for_check;
        if for_check && name != "names json by check" { shown.receipt.outcome.verdict = Verdict::Failed; }
        let args = ShowArgs { target: "search-unit".into(), log: false, json, tests: true };
        assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code, ..Answer::default() }, "{name}");
    }

    // names unavailable by disputed check: a disputed check never exits 0, even when its names are not here
    let mut shown = found(None).unwrap().unwrap();
    shown.for_check = true;
    shown.disputed = true;
    let args = ShowArgs { target: "search-unit".into(), log: false, json: false, tests: true };
    let stdout = "tn: the names of receipt 0123456789abcdef's tests are not here: they are kept in validation/tensile/ with a shared receipt\n\
                  next: receipts disagree on this code: tn run search-unit --fresh settles it\n".to_string();
    assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code: 5, ..Answer::default() });

    // names unavailable by id on a failed receipt: test names not here keep the verdict's code
    let mut shown = found(None).unwrap().unwrap();
    shown.receipt.outcome.verdict = Verdict::Failed;
    let args = ShowArgs { target: "0123456789abcdef".into(), log: false, json: false, tests: true };
    let stdout = "tn: the names of receipt 0123456789abcdef's tests are not here: they are kept in validation/tensile/ with a shared receipt\n\
                  next: run it here to list them: tn run search-unit --fresh\n".to_string();
    assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code: 1, ..Answer::default() });

    // missing log by id on a failed receipt: a log not here exits 0 with the step that gets it
    let mut shown = found(None).unwrap().unwrap();
    shown.receipt.outcome.verdict = Verdict::Failed;
    let args = ShowArgs { target: "0123456789abcdef".into(), log: true, json: false, tests: false };
    let stdout = format!("{GONE}next: run it here to keep its log: tn run search-unit --fresh\n");
    assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code: 0, ..Answer::default() });
}
