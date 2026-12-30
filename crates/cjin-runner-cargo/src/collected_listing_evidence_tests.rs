// codechi:test zit
use crate::evidence_fixture::{evidence, with_cargo, RecordingRows};
use std::sync::Arc;
use cjin_runner::ListingError;

fn listing_with_build_evidence(changed: Option<&str>) {
    let source = RecordingRows { changed: changed.map(str::to_owned), ..Default::default() };
    let expected = cjin_rows::RunEvidence {
        created: ["/repo/target/generated".into()].into(),
        removed: ["/repo/target/removed".into()].into(),
        renamed: [("/repo/target/renamed-to".into(), "/repo/target/renamed-from".into())].into(),
        unresolved: ["/repo/target/unresolved".into()].into(),
    };
    with_cargo(&source, |cargo| {
        cargo.builds.lock().unwrap().insert("r".into(), Ok(crate::CargoBuild::default()));
        let mut held = cargo.build_evidence.lock().unwrap();
        held.publish_listing(&["r".into()], true, Some(&Arc::new(expected.clone())));
        held.publish_listing(&["other".into()], true, Some(&Arc::new(evidence("/repo/target/other"))));
        drop(held);
        let runner = cjin_cases::RunnerConfig { name: "cargo".into(), kind: "cargo".into(), roots: vec![], program: None };
        let result = cargo.collected_listing(&runner, "r");
        match changed {
            None => assert_eq!(result.unwrap().evidence, expected),
            Some(name) => assert!(matches!(result, Err(ListingError::Pending {
                unkept: Some(cjin_runner::Unkept::Changed(ref actual)), ..
            }) if actual == name)),
        }
    });
    let calls = source.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].0.iter().any(|row| row.kind == "list" && row.name == "r"));
    assert_eq!(calls[0].2, Some(expected));
}

macro_rules! listing_evidence_cases {
    ($($name:ident: $changed:expr),+ $(,)?) => {
        $(#[test] fn $name() { listing_with_build_evidence($changed); })+
    };
}

listing_evidence_cases! {
    listing_forwards_build_evidence_on_success: None,
    listing_forwards_build_evidence_when_changed: Some("src/lib.rs"),
}

#[test]
fn unknown_inputs_judge_changes_with_the_build_evidence_only_in_its_listing_window() {
    let source = RecordingRows { changed: Some("r/src/lib.rs".into()), ..Default::default() };
    let expected = evidence("/repo/target/generated");
    with_cargo(&source, |cargo| {
        cargo.rebuilt.lock().unwrap().insert("r".into());
        cargo.builds.lock().unwrap().insert("r".into(), Ok(crate::CargoBuild {
            unknown: Some("dep-info missing".into()), ..Default::default()
        }));
        cargo.build_evidence.lock().unwrap().publish_listing(&["r".into()], true, Some(&Arc::new(expected.clone())));
        let runner = cjin_cases::RunnerConfig { name: "cargo".into(), kind: "cargo".into(), roots: vec![], program: None };
        for _ in 0..2 {
            assert!(matches!(cargo.collected_listing(&runner, "r"), Err(ListingError::Pending {
                tracer_reason: Some(_), unkept: Some(cjin_runner::Unkept::Changed(name)), ..
            }) if name == "r/src/lib.rs"));
        }
    });
    let calls = source.calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].2, Some(expected));
    assert_eq!(calls[1].2, None);
}
