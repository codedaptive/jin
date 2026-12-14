use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tracelib");
    println!("cargo:rerun-if-env-changed=PROCIO_TYPE_CHECK");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default()).join("jin_tracer");
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => build_macos(&out),
        Ok("windows") if cross_type_check() => {
            println!(
                "cargo:warning=the Windows tracer library was skipped for a type-check (PROCIO_TYPE_CHECK=1, cross target)"
            );
            write_empty(&out);
        }
        Ok("windows") => build_windows(&out),
        _ => write_empty(&out),
    }
}

fn cross_type_check() -> bool {
    env::var("PROCIO_TYPE_CHECK").as_deref() == Ok("1") && env::var("HOST").ok() != env::var("TARGET").ok()
}

/// Compiles `tracelib/macos/lib.rs` as a dylib into `out`. The library includes procio's own
/// `src/trace/macos/trace_env.rs`, so that file is watched too.
fn build_macos(out: &Path) {
    println!("cargo:rerun-if-changed=src/trace/macos/trace_env.rs");
    println!("cargo:rerun-if-changed=src/trace/macos/tool_image.rs");
    println!("cargo:rerun-if-changed=src/protected_folders.rs");
    println!("cargo:rerun-if-changed=src/under_protected_folder.rs");
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let target = env::var("TARGET").unwrap_or_default();
    let mut compiler = Command::new(rustc);
    let assembly = out.with_extension("s");
    if target == "aarch64-apple-darwin" {
        // Include std in the assembly so both slices contain exactly the same hooks.
        compiler.args(["-C", "lto=fat", "-C", "codegen-units=1"])
            .arg(format!("--emit=link,asm={}", assembly.display()));
    }
    let output = compiler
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
    if target == "aarch64-apple-darwin" {
        build_universal(out, &assembly);
    }
}

/// System executables use arm64e. dyld chooses the matching slice for each launch.
fn build_universal(out: &Path, assembly: &Path) {
    let clang = PathBuf::from(env::var_os("CC").unwrap_or_else(|| "clang".into()));
    let native = out.with_extension("arm64");
    let system = out.with_extension("arm64e");
    fs::rename(out, &native).expect("keep the arm64 tracer");
    let status = Command::new(&clang).args(["-arch", "arm64e", "-dynamiclib", "-mmacosx-version-min=11.0"])
        .arg(assembly).arg("-o").arg(&system).status().expect("start clang");
    assert!(status.success(), "could not assemble the arm64e tracer");
    let llvm = clang.with_file_name("llvm-lipo");
    let lipo = if llvm.is_file() { llvm } else { PathBuf::from("lipo") };
    let status = Command::new(lipo).arg("-create").arg(native).arg(system).arg("-output").arg(out)
        .status().expect("start lipo");
    assert!(status.success(), "could not combine the two tracer slices");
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
