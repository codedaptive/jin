use crate::{call_store::fixture::with_reads, listing_build::ListingBuild, BuildFor, Cargo};
use cjin_rows::WatchMode;
use cjin_runner::{BuildRecords, ListingError, Runner};
use cjin_store::BuildReads;
use store_memory::Memory;

fn routed(purpose: BuildFor<'_>, home: &str, owner: &str, other: &str) {
    with_reads(Ok(None), |base| {
        let store = Memory::default();
        let cargo = Cargo::new(base.ctx).with_build_reads(&store).with_watch_mode(WatchMode::Files);
        if let BuildFor::Listing(root) = purpose { cargo.claim_listing_builds(root); }
        let (args, wanted, listing) = cargo.program_targets("app/Cargo.toml", &[("tools/cli".into(), "cli-id".into())], home, purpose);
        assert_eq!(wanted, ["tools/cli"]);
        assert_eq!(&args[args.len() - 3..], ["-p", "cli-id", "--bins"]);
        let mut batch = ListingBuild::for_owner(listing);
        batch.written.push(("cli".into(), vec!["bin/tool".into()]));
        let staged = batch.stage(&cargo, &store, (&wanted, listing.is_some()), None);
        assert_eq!(staged, BuildRecords::default());
        let kept = Err(ListingError::Failed { message: "failed".into(), reads: vec![] });
        assert_eq!(cargo.take_listing_build_records(other), BuildRecords::default());
        if purpose == BuildFor::Prebuild { cargo.claim_listing_builds(owner); }
        cargo.settle_listing(owner, &kept);
        assert_eq!(cargo.take_listing_build_records(owner), BuildRecords {
            reads: vec![], writes: vec![("cli".into(), vec!["bin/tool".into()])],
        });
        cargo.settle_listing(other, &kept);
        assert_eq!(cargo.take_listing_build_records(other), BuildRecords::default());
        assert_eq!(store.build_writes("cli").unwrap(), None);
        assert_eq!(cargo.store.build_writes(&store, "cli"), Some(vec!["bin/tool".into()]));
    });
}

#[test]
fn dependent_write_only_build_goes_to_the_requesting_listing_not_its_workspace_or_run() {
    routed(BuildFor::Listing("tools/cli"), "app", "tools/cli", "app");
}

#[test]
fn dependent_only_prebuild_settles_with_home_without_listing_the_program_owner() {
    routed(BuildFor::Prebuild, "app", "app", "tools/cli");
}
