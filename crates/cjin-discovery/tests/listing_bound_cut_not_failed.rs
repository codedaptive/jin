// codechi:test zit
use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_picked, MissingStore};
use cjin_runner::{ListingError, StopKind};
use cjin_store::Inventories;
use runner_fake::Fake;
use store_memory::Memory;

macro_rules! listing_cases {
    ($($name:ident: ($kind:expr, $test:expr, $message:expr, $cut:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let db = Memory::default();
            let configs = [RunnerConfig { name: "r".into(), kind: $kind.into(), roots: vec!["a".into()], program: None }];
            let runner = Fake { listing_error: Some(ListingError::Pending { faults: vec![],
                message: $message.into(), tracer_reason: None, tests: vec![$test.into()],
                stop: $cut.then_some(StopKind::Bound),
                unkept: None,
            }), ..Default::default() };
            let (tests, listed, _, refused) = discover_picked(
                &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| true,
            ).unwrap();
            assert!(tests.is_empty());
            assert!(listed.is_empty());
            assert!(db.inventories_of("r:a").unwrap().is_empty());
            if $cut {
                let (root, text, kind) = refused.stopped.as_ref().unwrap();
                assert_eq!(root, "r:a");
                assert_eq!(*kind, StopKind::Bound);
                assert!(!text.contains("root was listed"), "{text}");
                assert!(refused.pending.is_empty());
            } else {
                assert!(refused.stopped.is_none());
                assert_eq!(refused.failed, ["r:a"]);
                assert_eq!(refused.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), [$test]);
                assert!(refused.pending[0].1.iter().any(|reason| reason.contains("build failed before the bound")));
            }
        })+
    };
}

listing_cases! {
    pytest_bound_cut: ("pytest", "r:a/test_partial.py::test_partial", "pytest listing was stopped at the bound --within gave this invocation", true),
    cargo_bound_cut: ("cargo", "r:a/unit/lib::partial", "cargo listing was stopped at the bound --within gave this invocation", true),
    pytest_own_failure: ("pytest", "r:a/test_partial.py::test_partial", "1:build failed before the bound; output said it was stopped at the bound --within gave this invocation", false),
    cargo_own_failure: ("cargo", "r:a/unit/lib::partial", "1:build failed before the bound; output said it was stopped at the bound --within gave this invocation", false),
}
