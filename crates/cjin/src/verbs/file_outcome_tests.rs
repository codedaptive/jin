// codechi:test zut
use super::file_outcome::file_outcome;
use cjin_rows::Reason;
use cjin_store::RecordTime::At;

#[test]
fn file_outcome_selects_the_counted_result_across_keys() {
    for (case, newest, expected) in [
        ("no results", vec![None, None], None),
        ("newer error over older pass", vec![Some((10, "pass", "pass")), Some((20, "error", "error"))], Some(("error", "error"))),
        ("newer none over older pass", vec![Some((10, "pass", "pass")), Some((20, "", "none"))], Some(("", "none"))),
        ("older none under newer fail", vec![Some((10, "", "none")), Some((20, "fail", "fail"))], Some(("fail", "fail"))),
        ("older none and newer skip", vec![Some((10, "", "none")), Some((20, "skip", "skipped"))], Some(("", "none"))),
        ("older fail and newer skip", vec![Some((10, "fail", "fail")), Some((20, "skip", "skipped"))], Some(("fail", "fail"))),
        ("older pass and newer skip", vec![Some((10, "pass", "pass")), Some((20, "skip", "skipped"))], Some(("skip", "skipped"))),
        ("pass newer than skip", vec![Some((10, "skip", "skipped")), Some((20, "pass", "pass"))], Some(("pass", "pass"))),
        ("older fail, pass, and newer skip", vec![Some((10, "fail", "fail")), Some((20, "pass", "pass")), Some((30, "skip", "skipped"))], Some(("fail", "fail"))),
        ("none among results is ignored", vec![Some((10, "pass", "pass")), None, Some((20, "error", "error"))], Some(("error", "error"))),
        ("equal time skip replaces pass", vec![Some((20, "pass", "pass")), Some((20, "skip", "skipped"))], Some(("skip", "skipped"))),
        ("equal time results choose first key", vec![Some((20, "fail", "fail")), Some((20, "error", "error"))], Some(("fail", "fail"))),
        ("disputed result has no reason", vec![Some((10, "pass", "pass")), Some((20, "conflict", "disputed"))], Some(("conflict", "disputed"))),
    ] {
        let newest: Vec<_> = newest.into_iter().map(|row| {
            row.map(|(time, id, outcome)| (At(time), id.to_owned(), outcome.to_owned(), Some(Reason::Signal(id.to_owned()))))
        }).collect();
        let expected = expected.map(|(id, outcome)| (id.to_owned(), outcome.to_owned(),
            (!matches!(outcome, "disputed" | "skipped")).then(|| Reason::Signal(id.to_owned()))));
        assert_eq!(file_outcome(&newest), expected, "{case}");
    }
}
