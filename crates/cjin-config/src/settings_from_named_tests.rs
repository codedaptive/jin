// codechi:test zut
use crate::{settings_from_named, PlaceRead};
use cjin_cases::ToolFault;
use std::path::Path;

macro_rules! named_rows {
    ($($name:ident: ($text:expr, $path:expr, $expected:expr)),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let result = settings_from_named(PlaceRead::Text($text.into()), Path::new($path));
                match $expected {
                    None => {
                        let config = result.unwrap();
                        assert_eq!(config.levels, ["zut", "zit"]);
                        assert_eq!(config.outside, ["vendor"]);
                    }
                    Some(parts) => {
                        let error = result.err().unwrap();
                        assert_eq!(ToolFault::from_text(&error).unwrap().reason, "bad-config");
                        let cause = ToolFault::cause(&error).unwrap();
                        for part in parts {
                            assert!(cause.contains(part), "missing {part:?} in {cause:?}");
                        }
                    }
                }
            }
        )+
    };
}

named_rows! {
    named_text_success: ("levels = [\"zut\", \"zit\"]\noutside = [\"vendor\"]\n", "/tmp/chosen.toml", None::<&[&str]>),
    named_text_syntax_error: ("levels = !\n", "/tmp/chosen.toml", Some(&["/tmp/chosen.toml", "TOML parse error", "line 1"][..])),
}
