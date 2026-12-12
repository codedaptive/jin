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
    fn checks_reply(&self, _: &Path) -> Result<(Vec<CheckReport>, Vec<String>), SeamError> {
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
    Ok(Some(Shown {
        receipt: show_fixture(true),
        folder: None,
        log: log.map(|l| l.as_bytes().to_vec()),
        tests: None,
        for_check: false,
        disputed: false,
        owed: vec![],
        fresh_age_ms: None,
        dispute: None,
        disputed_tests: vec![],
        others: vec![],
        flaky_counts: false,
        unmatched: None,
        not_answering: false,
        numbers: vec![],
        adhoc: vec![],
    }))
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
    r#""code":{"before":"c0de","after":"beef","commit":null,"clean":null,"sealed":true,"cover":"whole","paths":[],"#,
    r#""also":[],"starts":null,"pins":[]},"#,
    r#""command":null,"platform":"macos-arm64","machine":"m-1a2b","tools":{},"#,
    r#""tests":{"passed":3,"failed":0,"skipped":1,"failures":[],"flaky":[],"gone":[]},"numbers":[],"log":{"chars":0}"#,
);

const GONE: &str = "ccjin: the log of receipt 0123456789abcdef is not on this machine: a log stays in the store of the \
                    machine that ran the check\n";

/// ccjin run's step for search-unit owed linux-x86_64 and freebsd-x86_64.
const OWED: &str =
    "each platform the check names needs its own receipt: on linux-x86_64 and freebsd-x86_64, run: ccjin run search-unit";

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
            "ccjin: show cannot finish: git is not installed\nnext: install git\n".into(),
        ),
        (
            "no such receipt",
            Ok(None),
            false,
            false,
            2,
            "ccjin: nothing answers for 0123456789abcdef: no receipt has that id, and no receipt answers for a check of that name on its code here\n\
             next: ccjin status names each check's receipt\n"
                .into(),
        ),
        (
            "no such receipt, json",
            Ok(None),
            false,
            true,
            2,
            "{\"verb\":\"show\",\"error\":\"nothing answers for 0123456789abcdef\",\"exit\":2,\
             \"next\":\"ccjin status names each check's receipt\"}\n"
                .into(),
        ),
        (
            "facts",
            found(None),
            false,
            false,
            0,
            format!("{FACTS}next: the whole output: ccjin show 0123456789abcdef --log\n"),
        ),
        (
            "facts, json",
            found(None),
            false,
            true,
            0,
            format!(
                "{{\"verb\":\"show\",{MEMBERS},\"exit\":0,\
                 \"next\":\"the whole output: ccjin show 0123456789abcdef --log\"}}\n"
            ),
        ),
        (
            "log without a last newline",
            found(Some("running 1 test\ntest result: ok")),
            true,
            false,
            0,
            "running 1 test\ntest result: ok\nnext: the receipt's facts: ccjin show 0123456789abcdef\n".into(),
        ),
        (
            "log ending in a newline",
            found(Some("test result: ok\n")),
            true,
            false,
            0,
            "test result: ok\nnext: the receipt's facts: ccjin show 0123456789abcdef\n".into(),
        ),
        (
            "log, json",
            found(Some("test result: ok")),
            true,
            true,
            0,
            format!(
                "{{\"verb\":\"show\",{MEMBERS},\"log_text\":\"test result: ok\",\"exit\":0,\
                 \"next\":\"the receipt's facts: ccjin show 0123456789abcdef\"}}\n"
            ),
        ),
        (
            "log not on this machine",
            found(None),
            true,
            false,
            0,
            format!("{GONE}next: run it here to keep its log: ccjin run search-unit --fresh\n"),
        ),
        (
            "log not on this machine, json",
            found(None),
            true,
            true,
            0,
            format!(
                "{{\"verb\":\"show\",{MEMBERS},\"log_text\":null,\"exit\":0,\
                 \"next\":\"run it here to keep its log: ccjin run search-unit --fresh\"}}\n"
            ),
        ),
    ];
    for (name, seam, log, json, code, stdout) in rows {
        let args = ShowArgs { target: "0123456789abcdef".into(), log, json, tests: false, anywhere: false };
        let expected = Answer { stdout, code, ..Answer::default() };
        assert_eq!(verb_show(&args, &Fake(seam), Path::new("/r")), expected, "row: {name}");
    }

    let rows = [
        ("by check json", false, true, false, true, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":false,\"owed\":[],\"others\":[],\"exit\":0,\"next\":\"the whole output: ccjin show 0123456789abcdef --log\"}}\n")),
        ("disputed json", false, true, true, true, 5,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":true,\"owed\":[],\"others\":[],\"exit\":5,\"next\":\"receipts disagree on this code: ccjin run search-unit --fresh settles it\"}}\n")),
        ("missing log by check", true, false, false, true, 0,
         format!("{GONE}next: run it here to keep its log: ccjin run search-unit --fresh\n")),
        ("missing log by disputed check", true, false, true, true, 5,
         format!("{GONE}next: receipts disagree on this code: ccjin run search-unit --fresh settles it\n")),
    ];
    for (name, log, json, disputed, for_check, code, stdout) in rows {
        let mut shown = found(None).unwrap().unwrap();
        shown.for_check = for_check;
        shown.disputed = disputed;
        let args = ShowArgs { target: "search-unit".into(), log, json, tests: false, anywhere: false };
        assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code, ..Answer::default() }, "{name}");
    }

    // found for a check with platforms owed beside a proven receipt: one plain line after the facts in the facts view
    // only, an array in JSON; in every view the code is 6 and the next step is ccjin run's owed step
    let rows = [
        ("owed plain", false, false, None, 6,
         format!("{FACTS}owed     linux-x86_64, freebsd-x86_64\nnext: {OWED}\n")),
        ("owed json", true, false, None, 6,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":false,\"owed\":[\"linux-x86_64\",\"freebsd-x86_64\"],\"others\":[],\"exit\":6,\"next\":\"{OWED}\"}}\n")),
        ("owed with log", false, true, Some("test result: ok\n"), 6,
         format!("test result: ok\nnext: {OWED}\n")),
        ("owed, log not here", false, true, None, 6,
         format!("{GONE}next: {OWED}\n")),
    ];
    for (name, json, log, seam_log, code, stdout) in rows {
        let mut shown = found(seam_log).unwrap().unwrap();
        shown.for_check = true;
        shown.owed = vec!["linux-x86_64".to_string(), "freebsd-x86_64".to_string()];
        let args = ShowArgs { target: "search-unit".into(), log, json, tests: false, anywhere: false };
        assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code, ..Answer::default() }, "{name}");
    }

    let rows = [
        ("names plain", Some(vec!["t_alpha".to_string(), "t_beta".to_string()]), false, false, 0,
         "t_alpha\nt_beta\none entry per test the tool reports; a loop inside a test is one entry\nnext: the receipt's facts: ccjin show 0123456789abcdef\n".to_string()),
        ("names by failed check", Some(vec!["t_alpha".to_string()]), false, true, 1,
         "t_alpha\none entry per test the tool reports; a loop inside a test is one entry\nnext: the receipt's facts: ccjin show 0123456789abcdef\n".to_string()),
        ("names with failure", Some(vec!["t_alpha".to_string(), "t_quiet".to_string()]), false, false, 0,
         "t_alpha\nt_quiet  failed\none entry per test the tool reports; a loop inside a test is one entry\nnext: the receipt's facts: ccjin show 0123456789abcdef\n".to_string()),
        ("names json", Some(vec!["t_alpha".to_string(), "t_beta".to_string()]), true, false, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"test_names\":[\"t_alpha\",\"t_beta\"],\"tests_note\":\"one entry per test the tool reports; a loop inside a test is one entry\",\"exit\":0,\"next\":\"the receipt's facts: ccjin show 0123456789abcdef\"}}\n")),
        ("names json by check", Some(vec!["t_alpha".to_string()]), true, true, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":false,\"owed\":[],\"others\":[],\"test_names\":[\"t_alpha\"],\"tests_note\":\"one entry per test the tool reports; a loop inside a test is one entry\",\"exit\":0,\"next\":\"the receipt's facts: ccjin show 0123456789abcdef\"}}\n")),
        ("names unavailable by check", None, false, true, 1,
         "ccjin: the names of receipt 0123456789abcdef's tests are not here: they are kept in validation/jin/ with a shared receipt\nnext: run it here to list them: ccjin run search-unit --fresh\n".to_string()),
        ("names unavailable json", None, true, false, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"test_names\":null,\"tests_note\":\"one entry per test the tool reports; a loop inside a test is one entry\",\"exit\":0,\"next\":\"run it here to list them: ccjin run search-unit --fresh\"}}\n")),
    ];
    for (name, tests, json, for_check, code, stdout) in rows {
        let mut shown = found(None).unwrap().unwrap();
        shown.tests = tests;
        if name == "names with failure" { shown.receipt.tests.failures = show_fixture(false).tests.failures; }
        shown.for_check = for_check;
        if for_check && name != "names json by check" { shown.receipt.outcome.verdict = Verdict::Failed; }
        let args = ShowArgs { target: "search-unit".into(), log: false, json, tests: true, anywhere: false };
        assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code, ..Answer::default() }, "{name}");
    }

    // names unavailable by disputed check: a disputed check never exits 0, even when its names are not here
    let mut shown = found(None).unwrap().unwrap();
    shown.for_check = true;
    shown.disputed = true;
    let args = ShowArgs { target: "search-unit".into(), log: false, json: false, tests: true, anywhere: false };
    let stdout = "ccjin: the names of receipt 0123456789abcdef's tests are not here: they are kept in validation/jin/ with a shared receipt\n\
                  next: receipts disagree on this code: ccjin run search-unit --fresh settles it\n".to_string();
    assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code: 5, ..Answer::default() });

    // names unavailable by id on a failed receipt: test names not here keep the verdict's code
    let mut shown = found(None).unwrap().unwrap();
    shown.receipt.outcome.verdict = Verdict::Failed;
    let args = ShowArgs { target: "0123456789abcdef".into(), log: false, json: false, tests: true, anywhere: false };
    let stdout = "ccjin: the names of receipt 0123456789abcdef's tests are not here: they are kept in validation/jin/ with a shared receipt\n\
                  next: run it here to list them: ccjin run search-unit --fresh\n".to_string();
    assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code: 1, ..Answer::default() });

    // missing log by id on a failed receipt: a log not here exits 0 with the step that gets it
    let mut shown = found(None).unwrap().unwrap();
    shown.receipt.outcome.verdict = Verdict::Failed;
    let args = ShowArgs { target: "0123456789abcdef".into(), log: true, json: false, tests: false, anywhere: false };
    let stdout = format!("{GONE}next: run it here to keep its log: ccjin run search-unit --fresh\n");
    assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code: 0, ..Answer::default() });

    // a check id that sh would split is quoted as one word in the step that runs it, for the log and for the names
    for (log, step) in [
        (true, "run it here to keep its log: ccjin run 'a b' --fresh"),
        (false, "run it here to list them: ccjin run 'a b' --fresh"),
    ] {
        let mut shown = found(None).unwrap().unwrap();
        shown.receipt.check.id = "a b".into();
        let args = ShowArgs { target: "0123456789abcdef".into(), log, json: false, tests: !log, anywhere: false };
        let got = verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")).stdout;
        assert!(got.ends_with(&format!("next: {step}\n")), "{got}");
    }

    // an ad hoc receipt by id (`ccjin run -- cargo test`, no check file): no selector names its check, so the step
    // that runs it again is `ccjin run`, the option, `--` and its command words (spec s4)
    for (log, step) in [
        (true, "run it here to keep its log: ccjin run --fresh -- cargo test"),
        (false, "run it here to list them: ccjin run --fresh -- cargo test"),
    ] {
        let mut shown = found(None).unwrap().unwrap();
        shown.adhoc = vec!["cargo".into(), "test".into()];
        let args = ShowArgs { target: "0123456789abcdef".into(), log, json: false, tests: !log, anywhere: false };
        let got = verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")).stdout;
        assert!(got.ends_with(&format!("next: {step}\n")), "{got}");
    }

    // found for a check: each other named platform's newest receipt is one line after the facts, before next:, and an
    // object in the JSON `others` array; a receipt that stands only elsewhere names what differs and exits with its
    // verdict's code (proven 0); this machine's newest receipt whose verdict answers nothing names it and exits with its
    // verdict's code (hung 5, no tests 4)
    let other = receipts::Answer {
        receipt: receipts::Receipt { platform: "linux-x86_64".into(), ..show_fixture(false) },
        in_directory: true,
    };
    let differs = receipts::Mismatch::Platform { recorded: "linux-x86_64".into(), current: "macos-arm64".into() };
    let rows = [
        ("others plain", false, None, None, 0,
         format!("{FACTS}other    linux-x86_64  failed  receipt 8b21d04c7e11a3f2\nnext: the whole output: ccjin show 0123456789abcdef --log\n")),
        ("others json", true, None, None, 0,
         format!("{{\"verb\":\"show\",{MEMBERS},\"for_check\":true,\"disputed\":false,\"owed\":[],\"others\":[{{\"platform\":\"linux-x86_64\",\"verdict\":\"failed\",\"receipt\":\"8b21d04c7e11a3f2\"}}],\"exit\":0,\"next\":\"the whole output: ccjin show 0123456789abcdef --log\"}}\n")),
        ("unmatched plain", false, Some(differs.clone()), None, 0,
         "ccjin: no receipt answers check search-unit on this machine: receipt 0123456789abcdef (proven) was made on linux-x86_64, this machine is macos-arm64\nnext: ccjin run search-unit, or to see it: ccjin show search-unit --anywhere\n".to_string()),
        ("not answering plain", false, None, Some(Verdict::Hung), 5,
         "ccjin: no receipt answers check search-unit on this machine: its newest receipt 0123456789abcdef (hung) answers nothing: killed after 600 s\nnext: ccjin run search-unit\n".to_string()),
        ("not answering json", true, None, Some(Verdict::Hung), 5,
         r#"{"verb":"show","error":"no receipt answers check search-unit on this machine","receipt":"0123456789abcdef","verdict":"hung","reason":"killed after 600 s","exit":5,"next":"ccjin run search-unit"}"#.to_string() + "\n"),
        ("not answering no tests plain", false, None, Some(Verdict::NoTests), 4,
         "ccjin: no receipt answers check search-unit on this machine: its newest receipt 0123456789abcdef (no tests) answers nothing: killed after 600 s\nnext: ccjin run search-unit\n".to_string()),
    ];
    for (name, json, unmatched, not_answering, code, stdout) in rows {
        let mut shown = found(None).unwrap().unwrap();
        shown.for_check = true;
        shown.others = vec![other.clone()];
        shown.unmatched = unmatched;
        if let Some(verdict) = not_answering {
            shown.not_answering = true;
            shown.receipt.outcome.verdict = verdict;
            shown.receipt.outcome.reason = "killed after 600 s".into();
        }
        let args = ShowArgs { target: "search-unit".into(), log: false, json, tests: false, anywhere: false };
        assert_eq!(verb_show(&args, &Fake(Ok(Some(shown))), Path::new("/r")), Answer { stdout, code, ..Answer::default() }, "{name}");
    }
}
