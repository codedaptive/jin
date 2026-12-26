// codechi:test zit
mod stand_ins;

use cjin_store_contract::build_reads_suite;
use stand_ins::Repo;
use store_memory::Memory;

#[test]
fn counting_build_reads_contract() {
    let memory = Memory::default();
    build_reads_suite(|| stand_ins::counting::Counting::new(&memory));
}

#[test]
fn refusing_build_reads_contract() {
    let repo = Repo::new();
    build_reads_suite(|| stand_ins::refusing::Refusing(
        &repo.store, &repo.refuse, &repo.asked, &repo.unreadable, &repo.unusable, &repo.unusable_at,
        &repo.save_fails, Default::default(), Default::default(), &repo.newest_unusable,
        &repo.unreadable_output, &repo.reads_window, &repo.set_aside, &repo.newest_unusable_with_rows, &repo.damaged,
        &repo.reads_window.lift_latch,
    ));
}
