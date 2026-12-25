//! The crate's integration tests, linked into one test binary.

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod bin;
mod fonts;
mod guards;
mod oracle;
#[cfg(feature = "prop")]
mod prop;
mod source_limits;
