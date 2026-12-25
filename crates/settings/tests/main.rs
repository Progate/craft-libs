//! Integration tests, built into the library's own test executable.

// These use `tempfile`, the file system and `MemoryFiles`, none of which a browser build has.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod common;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod merge;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod migrate;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod recovery;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod store;

mod local_storage;
