// codechi:test zut
use crate::store_ready_fault::store_ready_fault;
use cjin_cases::{TestCase, TestKind};
use cjin_discovery::MissingStore;
use cjin_report::{Answer, Report};
use cjin_store::{Deadline, History};
use std::time::Duration;
use store_memory::Memory;

macro_rules! store_ready_fault_rows {
    ($($name:ident: ($unusable:literal, $failed_answer:literal, $error:expr, $exit:literal, $faults:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let memory = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
            let missing = MissingStore::new(&memory);
            if $unusable { missing.findings().unwrap(); }
            let mut report = Report::default();
            if $failed_answer {
                report.answered.push((
                    TestCase { id: "py:test::one".into(), runner: "py".into(), kind: TestKind::Pytest { node: "test::one".into() } },
                    Answer { outcome: "fail".into(), result_id: "real".into(), message: "failure details".into(), reason: None },
                ));
            }
            assert_eq!(store_ready_fault(&missing, &mut report).as_ref().map_err(String::as_str), $error);
            assert_eq!(report.exit, $exit);
            assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), $faults);
        })+
    };
}

store_ready_fault_rows! {
    usable_store: (false, false, Ok(&()), 0, Vec::<&str>::new()),
    unusable_store: (true, false, Err("4:store not ready, nothing run: findings: the store's reads passed their 0 s budget\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), 4, vec!["store-not-ready"]),
    unusable_store_after_failed_answer: (true, true, Err("4:store not ready, nothing run: findings: the store's reads passed their 0 s budget\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), 1, vec!["store-not-ready"]),
}
