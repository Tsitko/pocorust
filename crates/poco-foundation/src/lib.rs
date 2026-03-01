//! Foundation layer for shared core types and error abstractions.
//!
//! Stage 0 only defines the crate boundary. Real types land in stage 1.

#![cfg_attr(not(feature = "std"), no_std)]

/// Marker error type used until stage 1 defines the real error model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceholderError;
