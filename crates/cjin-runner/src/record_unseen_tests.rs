// codechi:test zut
mod record_unseen {
    use crate::{Met, UnseenProgram};
    use procio::UnseenWhy::{Protected, ReadLost};
    use std::sync::Mutex;

    #[test]
    fn keeps_distinct_program_reason_and_context_in_first_seen_order() {
        let running = |name: &str, reason| UnseenProgram {
            program: name.into(), reason, met: Met::Running { test: "case".into() },
        };
        let first = || running("tool", Protected);
        let lost = || running("tool", ReadLost);
        let listing = || UnseenProgram { met: Met::Listing { root: "kit".into() }, ..first() };
        let other = || running("other", Protected);
        for (before, program, expected) in [
            (vec![], first(), vec![first()]),
            (vec![first(), other()], first(), vec![first(), other()]),
            (vec![first()], lost(), vec![first(), lost()]),
            (vec![first()], listing(), vec![first(), listing()]),
            (vec![first(), lost()], other(), vec![first(), lost(), other()]),
        ] {
            let list = Mutex::new(before);
            crate::record_unseen(&list, program);
            assert_eq!(list.into_inner().unwrap(), expected);
        }
    }
}
