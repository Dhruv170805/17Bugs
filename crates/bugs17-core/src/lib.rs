#![forbid(unsafe_code)]

//! Deterministic core foundation for **17 Bugs**.
//!
//! Zero cloud networking, zero `unsafe`, zero swallowed errors.

pub mod error;
pub mod hash;
pub mod intent;
pub mod sandbox;
pub mod scanner;

pub use error::{CoreError, CoreResult};
pub use hash::{canonical_json, sha256_hex};
pub use intent::{damerau_levenshtein, normalize_with_lexicon, NormalizedPrompt};
pub use sandbox::resolve_safe_path;
pub use scanner::{scan_text, FindingSeverity, SecurityFinding};
