use super::Memory;
use cjin_store::{SetAside, Store};

#[test]
fn with_set_aside_answers_the_given_paths() {
    let memory = Memory::default().with_set_aside(SetAside {
        old: "/tmp/x/proof.db".into(),
        new: "/tmp/x/proof.2.db".into(),
    });
    assert_eq!(memory.set_aside(), Some(SetAside {
        old: "/tmp/x/proof.db".into(),
        new: "/tmp/x/proof.2.db".into(),
    }));
}
