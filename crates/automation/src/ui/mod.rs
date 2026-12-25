//! The automation widgets. Every target.
//!
//! - [`actions`]: the Actions panel.
//! - [`agents`]: the Agents page of Preferences (desktop, feature `agents`).

pub mod actions;
#[cfg(all(feature = "agents", not(all(target_arch = "wasm32", target_os = "unknown"))))]
pub mod agents;
