//! Concurrency and synchronization primitives.

#![cfg(feature = "std")]

pub use poco_foundation as foundation;

/// Stage 0 placeholder proving the crate boundary and dependency direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncMarker;
