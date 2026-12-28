// codechi:test zut
use crate::{declined, Ending, RunError, StopKind};
use cjin_cases::{TestCase, TestKind};

#[test]
fn declined_passes_over_the_selection() {
    let cases = ["first", "second"].map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    });
    for selected in [vec![], vec![&cases[0]], vec![&cases[1], &cases[0]]] {
        assert_eq!(declined(&selected), RunError::from(Ending::NeverStarted {
            message: cjin_cases::PASSED_OVER.into(), stop: StopKind::PassedOver,
        }));
    }
}
