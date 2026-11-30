//! A Rust library for modeling musical chords, intervals, and pitch classes.
//!
//! This crate provides fundamental music theory abstractions:
//! - `Interval`: Represents the distance between two pitches (the "vector")
//! - `Pitch`: Represents an absolute pitch class within an octave (the "point")
//!
//! These types enable natural musical operations like transposition and interval calculation.

pub mod interval;
pub mod pitch;

// Flatten the public API for consumers
pub use interval::Interval;
pub use pitch::Pitch;
