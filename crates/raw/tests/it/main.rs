//! The integration tests, one module per file, linked into one test binary.

#[cfg(all(feature = "dng", not(all(target_arch = "wasm32", target_os = "unknown"))))]
mod decode_report;
#[cfg(feature = "dng")]
mod dng;
#[cfg(feature = "line-dng")]
mod dng_lines;
#[cfg(feature = "line-dng")]
mod dng_metadata;
mod raf_corpus_manifest;
#[cfg(feature = "dng")]
mod robust;
mod vendor_robust;
