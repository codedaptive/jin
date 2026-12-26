use super::rebase_dep_info;
use std::{fs, time::{Duration, UNIX_EPOCH}};

fn on_host(text: &str) -> String {
    let drive = if cfg!(windows) { "C:" } else { "" };
    let mut spelled = String::with_capacity(text.len());
    let mut at_start = true;
    for c in text.chars() {
        if c == '/' && at_start {
            spelled.push_str(drive);
        }
        at_start = c.is_whitespace();
        spelled.push(c);
    }
    spelled
}

#[test]
fn rebase_dep_info_preserves_text_and_mtime_and_checks_first_target() {
    let dir = tempfile::tempdir().unwrap();
    let nested = dir.path().join("nested");
    fs::create_dir(&nested).unwrap();
    let file = nested.join("unit.d");
    let stamp = UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    for (input, from_top, from_target, to_top, to_target, expected, valid) in [
        ("/old/build/a: /old/top/src.rs /old/top2/keep /old/build/dep\nunchanged: text\n",
         "/old/top", "/old/build", "/new/top", "/new/build",
         "/new/build/a: /new/top/src.rs /old/top2/keep /new/build/dep\nunchanged: text\n", true),
        ("/foreign/a: /old/top/src.rs\n/old/build/second: x\n",
         "/old/top", "/old/build", "/new/top", "/new/build",
         "/foreign/a: /new/top/src.rs\n/new/build/second: x\n", false),
        ("/same/build/a: /same/top/src.rs\n", "/same/top", "/same/build", "/same/top", "/same/build",
         "/same/build/a: /same/top/src.rs\n", true),
        ("/foreign/a: /same/top/src.rs\n", "/same/top", "/same/build", "/same/top", "/same/build",
         "/foreign/a: /same/top/src.rs\n", false),
    ] {
        let spelled = [input, from_top, from_target, to_top, to_target, expected].map(on_host);
        let [input, from_top, from_target, to_top, to_target, expected] = spelled.each_ref().map(String::as_str);
        fs::write(&file, input).unwrap();
        fs::File::options().write(true).open(&file).unwrap().set_modified(stamp).unwrap();
        assert_eq!(rebase_dep_info(dir.path(), from_top.as_ref(), from_target.as_ref(), to_top.as_ref(), to_target.as_ref()).unwrap(), valid, "{input}");
        assert_eq!(fs::read_to_string(&file).unwrap(), expected, "{input}");
        assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), stamp, "{input}");
    }
}
