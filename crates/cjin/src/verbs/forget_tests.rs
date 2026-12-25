// codechi:test zut
use crate::context::unresolved_tests::{unresolved, unresolved_fault};
use ccsrv_db::OpenMode;
use cjin_store::{Observations, RegistrationIndex, SavedRun};

#[test]
fn forget_in_sets_up_rows_only_for_stored_registrations() {
    for (case, stored, expected) in [
        ("nothing stored", false, Ok(None)),
        ("registration stored", true, Err(unresolved_fault())),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let ctx = unresolved(temp.path());
        let test = String::from("example");
        if stored {
            let db = cjin_store_db::open_store(&ctx.state_folder, &ctx.repo.id, OpenMode::Write).unwrap();
            db.save_run(&SavedRun {
                test: &test, key: "key", rows: &[cjin_rows::Row::new("wt", "example.rs", "hash")],
                duration_ms: 1, platform: "test", outcome: "error", output: "error", caller: "test", group: None,
            }).unwrap();
            let registrations = db.registrations_of(std::slice::from_ref(&test)).unwrap();
            assert!(registrations.by_test.get(&test).is_some_and(|keys| keys.contains_key("key")), "{case}");
        }
        let mut feedback = Vec::new();
        let result = super::forget_in(ctx, &Default::default(), &test, &String::from("reason"), &mut feedback);
        assert_eq!(result, expected, "{case}");
        assert!(feedback.is_empty(), "{case}: {feedback:?}");
    }
}
