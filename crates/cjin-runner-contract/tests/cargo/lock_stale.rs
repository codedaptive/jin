// codechi:test rit
use super::*;
use super::review_k12::{isolated, write};
use cjin_cases::ToolFault;

fn tracked_lock(deleted: bool) {
    let tracked = ["sample/Cargo.toml", "sample/Cargo.lock", "sample/src/lib.rs", "sample/slow/Cargo.toml", "sample/slow/src/lib.rs"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        generate_lock(top);
        let lock = top.join("sample").join("Cargo.lock");
        let bytes = fs::read(&lock).unwrap();
        write(top, "sample/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[dependencies]\nslow={path='slow'}\n");
        write(top, "sample/slow/Cargo.toml", "[package]\nname='slow'\nversion='0.1.0'\nedition='2021'\n");
        write(top, "sample/slow/src/lib.rs", "pub fn one() {}\n");
        if deleted { fs::remove_file(&lock).unwrap(); }
        tracer_fake::settle(top, Some(ctx.state));
        let result = Cargo::new(ctx).list(&ctx.config.runners[0], "sample");
        let met = match result {
            Err(cjin_runner::ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, .. }) => {
                let [met]: [_; 1] = faults.try_into().unwrap();
                assert_eq!(message, met.cause);
                met
            }
            Err(other) => panic!("expected the lock-stale fault: {other:?}"),
            Ok(_) => panic!("tracked stale or missing lock was accepted"),
        };
        let slower = format!("cargo update --workspace --manifest-path {}/Cargo.toml, then commit {}/Cargo.lock, then the same command", top.join("sample").display(), top.join("sample").display());
        assert_eq!(met.fault, ToolFault::new("lock-stale", &slower));
        assert!(met.cause.contains(lock.to_str().unwrap()), "{}", met.cause);
        assert_eq!(fs::read(&lock).ok().as_deref(), if deleted { None } else { Some(bytes.as_slice()) });
    });
}

macro_rules! tracked_lock_rows {
    ($($name:ident: $deleted:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            if isolated(concat!("cargo::lock_stale::", stringify!($name))) { tracked_lock($deleted); }
        })+
    };
}

tracked_lock_rows! {
    tracked_stale_lock_is_not_updated: false,
    tracked_deleted_lock_is_not_created: true,
}
