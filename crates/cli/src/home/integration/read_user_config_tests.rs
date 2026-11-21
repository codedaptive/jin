use super::ScratchHome;
use crate::home::read_user_config;
use std::fs;

#[test]
fn no_home_has_no_config() {
    assert_eq!(read_user_config(None), None);
}

#[test]
fn missing_file_has_no_config() {
    let home = ScratchHome::new();
    assert_eq!(read_user_config(Some(&home.0)), None);
}

#[test]
fn reads_config_text_from_tensile_config_directory() {
    let home = ScratchHome::new();
    let dir = home.0.join(".config/tensile");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("config.toml"), "# preference\nsavings_line = false\n").unwrap();

    assert_eq!(
        read_user_config(Some(&home.0)),
        Some("# preference\nsavings_line = false\n".to_owned())
    );
}
