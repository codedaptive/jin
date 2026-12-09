//! The build script: builds the tracer library for the learning run (spec s8) and leaves its bytes at
//! `$OUT_DIR/jin_tracer`, which `src/trace/<platform>/` embeds (`include_bytes!`). ccjin ships as one binary with
//! nothing installed beside it, so the library travels inside it and procio writes it out for each traced run.
//!
//! On macOS the library is `tracelib/macos/`, on Windows `tracelib/windows/`: plain Rust with no crate dependencies,
//! compiled as a dynamic library by the same `RUSTC` for the same `TARGET` as procio. A failed compile fails the
//! build: a ccjin without its tracer is never shipped. A platform whose library is not built here gets an empty file.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tracelib");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default()).join("jin_tracer");
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => build_macos(&out),
        Ok("windows") => build_windows(&out),
        _ => write_empty(&out),
    }
}

/// Compiles `tracelib/macos/lib.rs` as a dylib into `out`. The library includes procio's own
/// `src/trace/macos/trace_env.rs`, so that file is watched too.
fn build_macos(out: &Path) {
    println!("cargo:rerun-if-changed=src/trace/macos/trace_env.rs");
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let target = env::var("TARGET").unwrap_or_default();
    let output = Command::new(rustc)
        .args(["--edition", "2021", "--crate-type", "cdylib", "--crate-name", "jintrace"])
        .args(["-C", "opt-level=2", "-C", "panic=abort", "--target", &target, "-o"])
        .arg(out)
        .arg(Path::new("tracelib").join("macos").join("lib.rs"))
        .output();
    match output {
        Ok(output) if output.status.success() => {}
        Ok(output) => panic!("the macOS tracer library did not compile:\n{}", String::from_utf8_lossy(&output.stderr)),
        Err(error) => panic!("rustc could not be started for the macOS tracer library: {error}"),
    }
}

/// Compiles `tracelib/windows/lib.rs` as a DLL beside `out` (`jin_trace.dll`, so the linker's side files keep their
/// usual names) and copies its bytes to `out`. The C runtime is linked in (`crt-static`): Windows looks for a DLL's
/// own dependencies beside the traced program and in the system folders, never beside the library, so a library
/// needing `vcruntime140.dll` would fail to load on a machine without the Visual C++ runtime. rustc's warnings for
/// the library are passed on as cargo warnings.
fn build_windows(out: &Path) {
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let target = env::var("TARGET").unwrap_or_default();
    let dll = out.with_file_name("jin_trace.dll");
    let output = Command::new(rustc)
        .args(["--edition", "2021", "--crate-type", "cdylib", "--crate-name", "jin_trace"])
        .args(["-C", "opt-level=2", "-C", "panic=abort", "-C", "target-feature=+crt-static"])
        .args(["--target", &target, "-o"])
        .arg(&dll)
        .arg(Path::new("tracelib").join("windows").join("lib.rs"))
        .output();
    match output {
        Ok(output) if output.status.success() => {
            for line in String::from_utf8_lossy(&output.stderr).lines().filter(|line| !line.is_empty()) {
                println!("cargo:warning=tracelib: {line}");
            }
        }
        Ok(output) => {
            panic!("the Windows tracer library did not compile:\n{}", String::from_utf8_lossy(&output.stderr))
        }
        Err(error) => panic!("rustc could not be started for the Windows tracer library: {error}"),
    }
    if let Err(error) = fs::copy(&dll, out) {
        panic!("could not copy {} to {}: {error}", dll.display(), out.display());
    }
}

/// An empty library: the platform's tracer is not built by this script.
fn write_empty(out: &Path) {
    if let Err(error) = fs::write(out, []) {
        panic!("could not write {}: {error}", out.display());
    }
}
