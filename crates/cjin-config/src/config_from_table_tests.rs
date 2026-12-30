// codechi:test zut
use crate::config_from_table;
use cjin_cases::ToolFault;
use std::path::Path;

macro_rules! old_config_rows {
    ($($name:ident: $path:expr),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let table = "[[check]]\nname = \"unit\"\n".parse::<toml::Table>().unwrap();
                let error = config_from_table(table, Path::new($path)).err().unwrap();
                assert_eq!(ToolFault::from_text(&error).unwrap().reason, "old-config");
                let cause = ToolFault::cause(&error).unwrap();
                assert!(cause.contains($path), "{cause}");
                assert!(cause.contains(&format!("git mv {}", $path)), "{cause}");
            }
        )+
    };
}

old_config_rows! {
    legacy_old_config_names_file_in_migration: "jin.toml",
    code_chi_old_config_names_file_in_migration: ".code-chi/jin.toml",
}

macro_rules! bad_check_rows {
    ($($name:ident: $text:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            let table = $text.parse::<toml::Table>().unwrap();
            let error = config_from_table(table, Path::new("jin.toml")).err().unwrap();
            assert_eq!(ToolFault::from_text(&error).unwrap().reason, "bad-config");
            let cause = ToolFault::cause(&error).unwrap();
            assert!(cause.contains("jin.toml"), "{cause}");
            assert!(cause.contains("check"), "{cause}");
        })+
    };
}

bad_check_rows! {
    scalar_check_is_bad_config: "check = 1",
    table_check_is_bad_config: "[check]",
    empty_check_array_is_bad_config: "check = []",
}
