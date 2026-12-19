// codechi:test zut
use crate::unlisted::unlisted;
use cjin_cases::{TestCase, TestKind};

#[test]
fn a_gone_file_reason_does_not_decide_which_root_hit_the_bound() {
    let pending = ["a", "b"].map(|root| {
        let node = format!("{root}/test.py::cart");
        let case = TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } };
        (case, vec![format!("py:{root}/test.py::cart tests gone.py, which no longer exists.")])
    });
    let ids: Vec<_> = unlisted(&pending, &["py:a".into()]).map(|case| case.id).collect();
    assert_eq!(ids, ["py:b/test.py::cart"]);
}
