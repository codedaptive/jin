use cjin_store::{BuildReads, ReadOnlyRefusal};

pub fn build_reads_read_only_suite<S: BuildReads>(store: &S, unit: &str, saved: &[String]) {
    let reads = store.build_reads(unit, "artifact");
    assert_eq!(store.build_writes(unit), Ok(Some(saved.to_vec())), "read only: the unit reads its saved files");
    let refused = store.save_build_writes(unit, &["replacement".into()]).expect_err("read only: saving build writes is refused");
    assert!(ReadOnlyRefusal::of(&refused).is_some(), "read only: the build writes refusal is a read-only refusal: {refused}");
    let refused = store.save_build_reads(unit, "artifact", &[]).expect_err("read only: saving build reads is refused");
    assert!(ReadOnlyRefusal::of(&refused).is_some(), "read only: the build reads refusal is a read-only refusal: {refused}");
    assert_eq!(store.build_reads(unit, "artifact"), reads, "read only: build reads are unchanged after the refused save");
    assert_eq!(store.build_writes(unit), Ok(Some(saved.to_vec())), "read only: the unit still reads its saved files after the refusals");
}
