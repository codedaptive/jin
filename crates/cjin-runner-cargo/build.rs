//! Records the host triple cjin is built for, the fallback when `rustc -vV` cannot run.

fn main() {
    println!("cargo:rustc-env=CJIN_HOST={}", std::env::var("TARGET").unwrap_or_default());
}
