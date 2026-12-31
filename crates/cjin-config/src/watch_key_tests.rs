// codechi:test zut
use super::config_from_text;
use std::path::Path;

macro_rules! watch_rows {
    ($( $name:ident: $text:literal => $expected:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let result = config_from_text($text, Path::new("jin.toml"));
                let expected: Option<bool> = $expected;
                match expected {
                    Some(expected) => assert_eq!(result.unwrap().watch, expected),
                    None => {
                        let error = result.unwrap_err();
                        assert!(error.contains("watch"), "{error}");
                        assert!(error.contains("invalid type") && error.contains("boolean"), "{error}");
                    }
                }
            }
        )+
    };
}

watch_rows! {
    missing_defaults_to_false: "" => Some(false),
    false_stays_false: "watch = false" => Some(false),
    true_stays_true: "watch = true" => Some(true),
    yes_string_is_refused: "watch = \"yes\"" => None,
    true_string_is_refused: "watch = \"true\"" => None,
    integer_is_refused: "watch = 1" => None,
}
