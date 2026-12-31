// codechi:test zut
use super::FatalReach;
use cjin_cases::ToolFault;

macro_rules! reach_rows {
    ($($name:ident: $line:expr => $expected:expr;)+) => {$ (
        #[test]
        fn $name() {
            let line = $line;
            assert_eq!(FatalReach::of(&line), $expected, "{line:?}");
        }
    )+};
}

reach_rows! {
    no_temp: {
        let (fault, cause) = ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
        fault.error(&cause)
    } => FatalReach::EveryLaunch;
    missing_tool: ToolFault::new("tool-missing", "install it").error("python3: pytest: not installed") => FatalReach::Runner;
    internal: ToolFault::internal().error("runner failed") => FatalReach::Runner;
    build: "1:Cargo build failed".to_string() => FatalReach::Root;
    plain: "lost".to_string() => FatalReach::Runner;
    build_with_name: "1:Cargo build failed: a".to_string() => FatalReach::Root;
    empty_build: "1:".to_string() => FatalReach::Root;
    internal_last_line: "4:runner failed\ntool fault: internal; slower path: x".to_string() => FatalReach::Runner;
    plain_build_message: "cargo build exited with exit status: 101".to_string() => FatalReach::Runner;
    empty: "".to_string() => FatalReach::Runner;
    store_failure: "4:store unusable for this call: read failed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".to_string() => FatalReach::EveryLaunch;
    read_only_refusal: ToolFault::read_only_refusal("save_build_reads") => FatalReach::EveryLaunch;
    prefixed_text_is_not_a_read_only_refusal:ToolFault::internal().error("database error: store opened read-only, write refused: save_runs") => FatalReach::Runner;
    build_takes_precedence: "1:build\ntool fault: store-not-ready; slower path: x".to_string() => FatalReach::Root;
}

macro_rules! strip_rows {
    ($($name:ident: $line:expr => $expected:expr;)+) => {$ (
        #[test]
        fn $name() {
            assert_eq!(FatalReach::strip_build_failed($line), $expected);
        }
    )+};
}

strip_rows! {
    strips_one_build_tag: "1:1:Cargo build failed" => "1:Cargo build failed";
    keeps_an_untagged_line: "4:runner failed" => "4:runner failed";
}
