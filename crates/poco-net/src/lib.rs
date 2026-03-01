//! Networking and socket abstractions.

#![cfg(feature = "std")]

pub use poco_foundation as foundation;
pub use poco_io as io;
pub use poco_sync as sync;

/// Stage 0 placeholder proving the crate boundary and dependency direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetMarker;
