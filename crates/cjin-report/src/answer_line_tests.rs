// codechi:test zut
use crate::{ran_line_tests::row, Answer};

#[test]
fn answer_line() {
    let case = row("fail").case;
    for (id, line) in [("", "answered fail py:t"), ("abc", "answered fail py:t (result abc)")] {
        let answer = Answer { outcome: "fail".into(), result_id: id.into(), message: "detail".into(), reason: None };
        assert_eq!(answer.line(&case), line);
    }
}
