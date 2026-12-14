//! Build the macOS test programs before the test runner starts tracing.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") || env::var("HOST") != env::var("TARGET") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let source = out.join("runtime.c");
    fs::write(&source, r#"#include <stdio.h>
int main(int argc, char **argv) {
    puts(VERSION);
    if (argc > 1) for (int i = 0; i < argc; ++i) puts(argv[i]);
}
"#).unwrap();
    let plist = out.join("runtime.plist");
    fs::write(&plist, r#"<plist version="1.0"><dict><key>com.apple.security.get-task-allow</key><true/></dict></plist>"#).unwrap();
    for variant in ["one", "two", "entitled", "loader", "executable", "plain"] {
        let program = out.join(variant);
        let mut cc = Command::new("/usr/bin/clang");
        cc.arg(&source).arg("-o").arg(&program).arg(format!("-DVERSION=\"{variant}\""));
        if matches!(variant, "loader" | "executable") {
            cc.arg(format!("-Wl,-rpath,@{variant}_path/lib"));
        }
        run(&mut cc);
        let mut sign = Command::new("/usr/bin/codesign");
        sign.args(["--force", "--sign", "-", "--identifier", "jin.runtime.fixture"]);
        if variant != "plain" {
            sign.args(["--options", "runtime"]);
        }
        if variant == "entitled" {
            sign.arg("--entitlements").arg(&plist);
        }
        run(sign.arg(program));
    }
}

fn run(command: &mut Command) {
    let result = command.output().unwrap();
    assert!(result.status.success(), "{command:?}: {result:?}");
}
