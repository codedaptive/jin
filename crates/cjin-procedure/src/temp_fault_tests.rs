use crate::temp_fault::temp_fault;
use cjin_discovery::Refused;
use std::collections::BTreeSet;

const FIRST: &str = "/tmp/x: Not a directory\ntool fault: no-temp-folder; slower path: retry";
const OTHER: &str = "tool fault: tool-missing; slower path: install";

macro_rules! rows {
    ($($name:ident: [$($source:literal => $message:expr),*] => $expected:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            let refused = Refused { faulted: vec![$(($source.into(), $message.into())),*], ..Default::default() };
            assert_eq!(temp_fault(&refused), $expected);
        })+
    };
}

rows! {
    first_cause_and_all_affected_roots: ["py:a" => OTHER, "py:c" => FIRST,
        "py:b" => "permission denied\ntool fault: no-temp-folder; slower path: retry"] => Some((
            "4:/tmp/x: Not a directory\ntool fault: no-temp-folder; slower path: retry".into(),
            BTreeSet::from(["py:b".into(), "py:c".into()]),
        )),
    another_fault: ["py:a" => OTHER] => None,
    no_fault: [] => None,
}
