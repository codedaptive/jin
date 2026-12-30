use crate::{build_evidence::BuildEvidence, call_store::fixture::with_reads, compilation::Compilation,
    evidence_fixture::evidence, listing_build::ListingBuild};
use std::{path::{Path, PathBuf}, sync::Arc, time::SystemTime};

fn unit(image: &str, fresh: bool) -> Compilation {
    Compilation {
        message: serde_json::json!({}), package: "pkg".into(), image: PathBuf::from(image),
        hash: String::new(), fresh,
    }
}

#[test]
fn a_retry_keeps_the_writer_of_each_surviving_image() {
    let mut held = BuildEvidence::default();
    let first = Arc::new(evidence("/repo/target/first"));
    let retry = Arc::new(evidence("/repo/target/retry"));
    let a = PathBuf::from("/repo/target/a");
    let b = PathBuf::from("/repo/target/b");
    held.record_images(&[unit("/repo/target/a", false), unit("/repo/target/b", false)], &first);
    assert!(Arc::ptr_eq(&held.by_image[&a], &held.by_image[&b]));
    assert!(held.by_root.is_empty());
    held.record_images(&[unit("/repo/target/a", true), unit("/repo/target/b", false)], &retry);
    held.publish_listing(&["pkg".into()], true, Some(&retry));
    assert!(Arc::ptr_eq(&held.by_image[&a], &first));
    assert!(Arc::ptr_eq(&held.by_image[&b], &retry));
    assert!(Arc::ptr_eq(&held.by_image[&b], &held.by_root["pkg"]));
}

#[test]
fn record_keeps_the_latest_writers_and_listing_roots() {
    let mut held = BuildEvidence::default();
    let image = PathBuf::from("/repo/target/harness");
    let first = Arc::new(evidence("/repo/target/first"));
    let relink = Arc::new(evidence("/repo/target/relinked"));
    let listing = Arc::new(evidence("/repo/target/listed"));
    held.record_images(&[unit("/repo/target/harness", false)], &first);
    held.publish_listing(&["a".into(), "b".into()], true, Some(&first));
    assert!(Arc::ptr_eq(&held.by_image[&image], &held.by_root["a"]));
    assert!(Arc::ptr_eq(&held.by_root["a"], &held.by_root["b"]));
    held.record_images(&[unit("/repo/target/harness", false)], &relink);
    assert!(Arc::ptr_eq(&held.by_root["a"], &first));
    held.publish_listing(&["a".into()], true, Some(&relink));
    assert!(Arc::ptr_eq(&held.by_image[&image], &relink));
    assert!(Arc::ptr_eq(&held.by_root["a"], &relink));
    assert!(Arc::ptr_eq(&held.by_root["b"], &first));
    held.record_images(&[unit("/repo/target/harness", true)], &listing);
    held.publish_listing(&["a".into()], true, Some(&listing));
    assert!(Arc::ptr_eq(&held.by_image[&image], &relink));
    assert!(Arc::ptr_eq(&held.by_root["a"], &listing));
    held.publish_listing(&[String::new()], true, Some(&first));
    assert!(Arc::ptr_eq(&held.by_root[""], &first));
    held.publish_listing(&[String::new()], true, Some(&listing));
    assert!(Arc::ptr_eq(&held.by_root[""], &listing));
    held.publish_listing(&["a".into()], false, Some(&relink));
    held.publish_listing(&[String::new()], true, None);
    assert!(!held.by_root.contains_key("a"));
    assert!(!held.by_root.contains_key(""));
    assert!(Arc::ptr_eq(&held.by_image[&image], &relink));
    assert!(Arc::ptr_eq(&held.by_root["b"], &first));
}

#[test]
fn failed_verification_keeps_the_relink_writer_without_publishing_a_listing() {
    with_reads(Ok(None), |cargo| {
        let image = "/repo/target/harness";
        let first = Arc::new(evidence("/repo/target/first"));
        cargo.build_evidence.lock().unwrap().record_images(&[unit(image, false)], &first);
        let trace = cjin_tracer::Traced { created: [PathBuf::from(image)].into(), ..Default::default() };
        let result = cargo.verify(Path::new("/repo"), &[unit(image, false)], &trace, false,
            SystemTime::UNIX_EPOCH, &serde_json::json!({}), &mut ListingBuild::default());
        assert!(result.is_err());
        let mut held = cargo.build_evidence.lock().unwrap();
        assert!(held.by_root.is_empty());
        held.record_images(&[unit(image, true)], &Arc::new(evidence("/repo/target/retry")));
        assert_eq!(held.by_image[Path::new(image)].as_ref(), &evidence(image));
    });
}
