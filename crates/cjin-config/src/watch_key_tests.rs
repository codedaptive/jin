// codechi:test zut
use super::{settings_from_named, PlaceRead};
use cjin_cases::{ToolFault, WatchCall, WatchMode};
use std::path::Path;

macro_rules! watch_rows {
    ($( $name:ident: $text:literal, $call:ident => $mode:ident, $ms:literal; )+) => {
        $(
            #[test]
            fn $name() {
                let config = settings_from_named(PlaceRead::Text($text.into()), Path::new("contract/jin.toml")).unwrap();
                let resolved = config.watch.resolve(WatchCall::$call);
                assert_eq!(resolved.mode, WatchMode::$mode);
                assert_eq!(resolved.settle_ms, $ms);
            }
        )+
    };
}

watch_rows! {
    missing_prove: "", Prove => Off, 0;
    missing_run: "", Run => Off, 0;
    missing_no_run: "", NoRun => Off, 0;
    false_prove: "watch = false", Prove => Off, 0;
    false_run: "watch = false", Run => Off, 0;
    false_no_run: "watch = false", NoRun => Off, 0;
    true_prove: "watch = true", Prove => Legacy, 0;
    true_run: "watch = true", Run => Legacy, 0;
    true_no_run: "watch = true", NoRun => Off, 0;
    table_default_prove: "[watch]", Prove => Off, 0;
    table_default_run: "[watch]", Run => Off, 0;
    table_default_no_run: "[watch]", NoRun => Off, 0;
    files_default_prove: "[watch]\nmode = \"files\"", Prove => Files, 1000;
    files_default_run: "[watch]\nmode = \"files\"", Run => Off, 0;
    files_default_no_run: "[watch]\nmode = \"files\"", NoRun => Off, 0;
    all_files_prove: "[watch]\nmode = \"files\"\nscope = \"all\"\nsettle_ms = 27", Prove => Files, 27;
    all_files_run: "[watch]\nmode = \"files\"\nscope = \"all\"\nsettle_ms = 27", Run => Files, 27;
    all_files_no_run: "[watch]\nmode = \"files\"\nscope = \"all\"\nsettle_ms = 27", NoRun => Off, 0;
    all_off_prove: "[watch]\nmode = \"off\"\nscope = \"all\"\nsettle_ms = 12", Prove => Off, 0;
    all_off_run: "[watch]\nmode = \"off\"\nscope = \"all\"\nsettle_ms = 12", Run => Off, 0;
    explicit_off_settle: "[watch]\nmode = \"off\"\nsettle_ms = 500", Prove => Off, 0;
    zero_directories: "[watch]\nmode = \"directories\"\nsettle_ms = 0", Prove => Directories, 0;
    explicit_prove_scope: "[watch]\nmode = \"directories\"\nscope = \"prove\"\nsettle_ms = 44", Run => Off, 0;
    overlay_mode_prove: "[watch]\nmode = \"files\"\nscope = \"all\"\nsettle_ms = 42\n[watch.prove]\nmode = \"directories\"", Prove => Directories, 42;
    overlay_mode_run: "[watch]\nmode = \"files\"\nscope = \"all\"\nsettle_ms = 42\n[watch.prove]\nmode = \"directories\"", Run => Files, 42;
    overlay_mode_no_run: "[watch]\nmode = \"files\"\nscope = \"all\"\nsettle_ms = 42\n[watch.prove]\nmode = \"directories\"", NoRun => Off, 0;
    overlay_delay_prove: "[watch]\nmode = \"directories\"\nscope = \"all\"\nsettle_ms = 42\n[watch.prove]\nsettle_ms = 0", Prove => Directories, 0;
    overlay_delay_run: "[watch]\nmode = \"directories\"\nscope = \"all\"\nsettle_ms = 42\n[watch.prove]\nsettle_ms = 0", Run => Directories, 42;
    overlay_both_prove: "[watch]\nmode = \"files\"\nscope = \"prove\"\nsettle_ms = 42\n[watch.prove]\nmode = \"off\"\nsettle_ms = 19", Prove => Off, 0;
    overlay_both_run: "[watch]\nmode = \"files\"\nscope = \"prove\"\nsettle_ms = 42\n[watch.prove]\nmode = \"off\"\nsettle_ms = 19", Run => Off, 0;
    overlay_both_no_run: "[watch]\nmode = \"files\"\nscope = \"prove\"\nsettle_ms = 42\n[watch.prove]\nmode = \"off\"\nsettle_ms = 19", NoRun => Off, 0;
    overlay_without_base: "[watch.prove]\nmode = \"files\"", Prove => Files, 1000;
}

macro_rules! bad_watch_rows {
    ($( $name:ident: $text:literal => $key:literal; )+) => {
        $(
            #[test]
            fn $name() {
                let error = settings_from_named(PlaceRead::Text($text.into()), Path::new("contract/jin.toml")).unwrap_err();
                assert_eq!(ToolFault::from_text(&error).unwrap().reason, "bad-config");
                let cause = ToolFault::cause(&error).unwrap();
                assert!(cause.starts_with("contract/jin.toml: "), "{cause}");
                assert!(cause.contains($key), "{cause}");
            }
        )+
    };
}

bad_watch_rows! {
    yes_string_is_refused: "watch = \"yes\"" => "watch";
    true_string_is_refused: "watch = \"true\"" => "watch";
    integer_is_refused: "watch = 1" => "watch";
    unknown_mode: "[watch]\nmode = \"legacy\"" => "mode";
    unknown_scope: "[watch]\nscope = \"run\"" => "scope";
    unknown_table_key: "[watch]\nextra = 1" => "extra";
    unknown_prove_key: "[watch.prove]\nextra = 1" => "extra";
    scope_in_prove: "[watch.prove]\nscope = \"all\"" => "scope";
    unknown_prove_mode: "[watch.prove]\nmode = \"legacy\"" => "mode";
    negative_delay: "[watch]\nsettle_ms = -1" => "settle_ms";
    fractional_delay: "[watch]\nsettle_ms = 0.5" => "settle_ms";
    negative_prove_delay: "[watch.prove]\nsettle_ms = -1" => "settle_ms";
    fractional_prove_delay: "[watch.prove]\nsettle_ms = 1.5" => "settle_ms";
    true_and_table: "watch = true\n[watch]\nmode = \"files\"" => "watch";
    false_and_table: "watch = false\n[watch]\nmode = \"off\"" => "watch";
}
