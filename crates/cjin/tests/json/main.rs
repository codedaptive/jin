// codechi:test rit
//! Check the command's entire stdout, including anything printed before or after the object.
#[path = "../support/scratch_ting.rs"]
mod scratch_ting;
#[path = "../support/cjin_under_test.rs"]
mod cjin_under_test;
mod fixture;
use fixture::Fixture;
mod forget;
mod read_only;
mod unusable_store;

#[test]
fn plain_config_error_is_json_exit_four_for_prove_and_proven() {
    let fixture = Fixture::new();
    fixture.config("[");
    for verb in ["prove", "proven"] {
        let value = fixture.run(&[verb, "--level", "zut"], 4);
        assert!(value["refusal"].as_str().unwrap().contains("jin.toml"), "{verb}: {value}");
    }
}

#[test]
fn an_unlisted_level_is_refused_before_anything_runs() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut','zit']");
    for verb in ["prove", "proven"] {
        let value = fixture.run(&[verb, "--level", "top"], 3);
        assert!(value["refusal"].as_str().unwrap().contains("top is not one of the levels in jin.toml (levels: zut, zit)"), "{value}");
        assert_eq!(value["ran"], 0);
    }
}

#[test]
fn an_undeclared_zone_is_refused() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']");
    for verb in ["prove", "proven"] {
        let value = fixture.run(&[verb, "--level", "zut", "--zone", "nowhere"], 3);
        assert!(value["refusal"].as_str().unwrap().contains("jin.toml declares no zone nowhere"), "{value}");
    }
}
