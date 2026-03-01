//! Filesystem abstractions and resource wrappers.
//!
//! This crate stays `std`-bound by design because filesystem access is OS-facing.

#![cfg(feature = "std")]

pub use poco_foundation as foundation;

/// Stage 0 placeholder proving the crate boundary and dependency direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilesystemMarker;
