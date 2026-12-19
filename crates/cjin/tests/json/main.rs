// codechi:test rit
//! Check the command's entire stdout, including anything printed before or after the object.
mod fixture;
use fixture::Fixture;
mod forget;
mod read_only;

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
fn an_unlisted_level_is_a_fault_before_anything_runs() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut','zit']");
    for verb in ["prove", "proven"] {
        let value = fixture.run(&[verb, "--level", "top"], 4);
        let message = value["refusal"].as_str().unwrap();
        assert!(message.contains("tool fault: unknown-level;") && message.contains("top") && message.contains("zut, zit"), "{value}");
        assert_eq!(value["ran"], 0);
    }
}

#[test]
fn an_undeclared_zone_is_a_usage_fault() {
    let fixture = Fixture::new();
    fixture.config("levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']");
    for verb in ["prove", "proven"] {
        let value = fixture.run(&[verb, "--level", "zut", "--zone", "nowhere"], 4);
        let message = value["refusal"].as_str().unwrap();
        assert!(message.contains("tool fault: usage;") && message.contains("nowhere"), "{value}");
    }
}
