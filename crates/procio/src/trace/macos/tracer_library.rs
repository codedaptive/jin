//! `TRACER_LIBRARY`: the macOS tracer library's bytes, which `build.rs` compiles from `tracelib/macos/`.

/// The tracer library, a dylib that procio writes into the run's trace folder and names in
/// `DYLD_INSERT_LIBRARIES`. Embedded because ccjin ships as one binary with nothing installed beside it.
pub(crate) const TRACER_LIBRARY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/jin_tracer"));
