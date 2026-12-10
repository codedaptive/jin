//! moot_switch: whether MOOT-aware mode is on for this call (spec s16, "The switch").
use crate::savings::config_value;

/// On when CCJIN_MOOT (`moot_var`) is `1`, off when it is `0`, whatever the config says; any other value, or none,
/// leaves it to `moot = true|false` in the text of `~/.config/ccjin/config.toml` (`config`). Off by default, and off
/// when the config file is ignored. Prints nothing: the warning for an ignored file is `savings_switch`'s.
pub fn moot_switch(config: Option<&str>, moot_var: Option<&str>) -> bool {
    match moot_var {
        Some("1") => true,
        Some("0") => false,
        _ => matches!(config_value(config, "moot"), Ok(Some(true))),
    }
}
