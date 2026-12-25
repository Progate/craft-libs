//! craft-ai — AI provider abstraction for the Craft suite.
//!
//! See `README.md` for the design: BYO API provider (OpenAI-compatible) +
//! one-click local models with capability detection.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

mod error;
mod provider;
mod registry;
mod translate;

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub mod fetch;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
#[cfg(feature = "local")]
pub mod local;
// `MachineCaps` is portable data the registry needs on every target; only
// the OS probe itself is native-only.
pub mod probe;

pub use error::AiError;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub use provider::OpenAiCompat;
pub use provider::{GenOpts, Provider, ProviderInfo};
pub use registry::{Arch, MODELS, ModelEntry, Quality, by_id, fits, suggest};
pub use translate::{PdfGrammar, Segment, TranslateGrammar, is_protected_token, segment, translate_segments};
