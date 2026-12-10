use super::config_value;

// (config file text, key, expected value or warning)
type Row<'a> = (Option<&'a str>, &'a str, Result<Option<bool>, String>);

#[test]
fn wo_cli_142_config_value() {
    let ignoring = "ccjin: ignoring ~/.config/ccjin/config.toml";
    let rows: [Row; 9] = [
        (None, "moot", Ok(None)),
        (Some(""), "moot", Ok(None)),
        (Some("stats = false"), "moot", Ok(None)),
        (Some("moot = true"), "moot", Ok(Some(true))),
        (Some("moot = true\nstats = false"), "stats", Ok(Some(false))),
        (Some("moot = true # on\nmoot = false"), "moot", Ok(Some(false))),
        (Some("moot = true\ncolour = true"), "moot", Err(format!("{ignoring}: unknown key colour"))),
        (Some("# mine\nmoot yes"), "moot", Err(format!("{ignoring}: line 2 does not parse"))),
        (Some("moot = 1"), "moot", Err(format!("{ignoring}: line 1 does not parse"))),
    ];
    for (config, key, expected) in rows {
        assert_eq!(config_value(config, key), expected, "{config:?} {key}");
    }
}
