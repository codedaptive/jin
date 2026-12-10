use super::moot_switch;

#[test]
fn moot_switch_follows_the_variable_then_the_config() {
    let rows: [(&str, Option<&str>, Option<&str>, bool); 11] = [
        ("nothing set is off", None, None, false),
        ("config on", Some("moot = true\n"), None, true),
        ("config off", Some("moot = false\n"), None, false),
        ("config without the key is off", Some("stats = false\n"), None, false),
        ("an ignored config is off", Some("moot = true\nbogus = true\n"), None, false),
        ("1 turns it on with no config", None, Some("1"), true),
        ("1 beats config off", Some("moot = false\n"), Some("1"), true),
        ("0 beats config on", Some("moot = true\n"), Some("0"), false),
        ("another value counts as unset: config on", Some("moot = true\n"), Some("yes"), true),
        ("another value counts as unset: no config", None, Some("true"), false),
        ("an empty value counts as unset", Some("moot = true\n"), Some(""), true),
    ];
    for (name, config, var, on) in rows {
        assert_eq!(moot_switch(config, var), on, "row: {name}");
    }
}
