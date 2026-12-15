//! `prove --level` keeps only the test roots of one level, before any test is listed.
use super::*;
use cjin_store::Inventories;

#[cfg(unix)]
#[test]
fn level_lists_only_its_roots_and_refuses_a_root_with_no_level() {
    let fixture = Fixture::new();
    fixture.pytest(2, "pass");
    let program = fixture.0.join("runner");
    let roots = "roots=[{ path='sample', level='zut' }, { path='wide', level='zit' }]";
    fixture.config(&format!("levels=['zut','zit']\n[[runner]]\nname='p'\nkind='pytest'\n{roots}\nprogram={program:?}"));
    let zut = fixture.run(&["prove", "--level", "zut", "--plan"], 0);
    assert_eq!(zut["inventory"], 2, "{zut}");
    assert!(fixture.store().inventories_of("p:wide").unwrap().is_empty());
    fixture.config(&format!("levels=['zut']\n[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']\nprogram={program:?}"));
    let refused = fixture.run(&["prove", "--level", "zut"], 3);
    assert!(refused["refusal"].as_str().unwrap().starts_with("p:sample has no level."), "{refused}");
    assert_eq!(refused["inventory"], 0);
}
