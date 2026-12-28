// codechi:test zut
use crate::launch_look::launch_look;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Allowance, Budget, ChecksPassed, Permit};
use std::time::Duration;

struct TimeLeft(Option<Duration>);

impl Budget for TimeLeft {
    fn fits(&self, need: Duration) -> bool {
        self.0.is_some_and(|left| need <= left)
    }

    fn spend(&self) {}
}

#[test]
fn launch_look_uses_zero_need_only_before_the_first_grant() {
    let cases = ["a", "b"].map(|id| (TestCase {
        id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() },
    }, vec![]));
    let a = &cases[0].0;
    let second = Some(Duration::from_secs(1));
    for (granted, left, a_ms, b_ms, same_file, expected) in [
        (false, second, 5000, 5000, false, true),
        (false, None, 5000, 5000, false, false),
        (true, second, 5000, 5000, false, false),
        (true, second, 5000, 500, false, true),
        (true, second, 600, 600, true, false),
        (true, second, 600, 600, false, true),
    ] {
        let budget = TimeLeft(left);
        let permit = Allowance::new(&budget, &ChecksPassed);
        permit.open(&[(a.id.clone(), a_ms), (cases[1].0.id.clone(), b_ms)].into());
        if granted {
            permit.head(&[a]);
            permit.start(&[a]).unwrap();
        }
        let mut launch = cjin_launch::Launch::default();
        launch.files.insert(a.id.clone(), "a.py".into());
        launch.files.insert(cases[1].0.id.clone(), if same_file { "a.py" } else { "b.py" }.into());
        assert_eq!(launch_look(&permit, &launch, &cases), expected, "{granted} {left:?} {a_ms} {b_ms} {same_file}");
    }
}
