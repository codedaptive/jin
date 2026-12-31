//! The injected library is built by rustc as a separate image, with no Rust library artifact.
#![cfg(target_os = "macos")]
#[path = "../common/mod.rs"]
mod common;
#[path = "../../tracelib/macos/signature.rs"]
mod signature;
#[path = "../../tracelib/macos/original_hash.rs"]
mod original_hash;
#[allow(dead_code)] // The cache uses the digest, not the tools directory name.
#[path = "../../src/trace/macos/tool_image.rs"]
mod tool_image;
mod signatures;
mod hashes;
