// codechi:test zit
use super::*;
use super::review_k12::{isolated, write};
use cjin_cases::ToolFault;

fn tracked_lock(deleted: bool) {
    let tracked = ["sample/Cargo.toml", "sample/Cargo.lock", "sample/src/lib.rs", "sample/slow/Cargo.toml", "sample/slow/src/lib.rs"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[dependencies]\nslow={path='slow'}\n");
        write(top, "sample/slow/Cargo.toml", "[package]\nname='slow'\nversion='0.1.0'\nedition='2021'\n");
        write(top, "sample/slow/src/lib.rs", "pub fn one() {}\n");
        let lock = top.join("sample/Cargo.lock");
        let bytes = b"version = 4\n\n[[package]]\nname = \"sample\"\nversion = \"0.1.0\"\n";
        if !deleted { fs::write(&lock, bytes).unwrap(); }
        let result = Cargo::new(ctx).list(&crate::listing_call(&ctx.config.runners[0], "sample"));
        let text = match result {
            Err(cjin_runner::ListingError::Fatal(text)) => text,
            Err(other) => panic!("expected the lock-stale fault: {other:?}"),
            Ok(_) => panic!("tracked stale or missing lock was accepted"),
        };
        let slower = format!("cargo update --workspace --manifest-path {}/Cargo.toml, then commit {}/Cargo.lock, then the same command", top.join("sample").display(), top.join("sample").display());
        assert_eq!(ToolFault::from_text(&text), Some(ToolFault::new("lock-stale", &slower)), "{text}");
        assert_eq!(text.lines().last(), Some(format!("tool fault: lock-stale; slower path: {slower}").as_str()));
        assert!(text.contains(lock.to_str().unwrap()), "{text}");
        assert_eq!(fs::read(&lock).ok().as_deref(), if deleted { None } else { Some(bytes.as_slice()) });
    });
}

#[test]
fn tracked_stale_lock_is_not_updated() {
    if isolated("cargo::lock_stale::tracked_stale_lock_is_not_updated") { tracked_lock(false); }
}

#[test]
fn tracked_deleted_lock_is_not_created() {
    if isolated("cargo::lock_stale::tracked_deleted_lock_is_not_created") { tracked_lock(true); }
}
