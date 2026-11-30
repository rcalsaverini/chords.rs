//! A Rust library for modeling musical chords and absolute pitches.
//!
//! This crate provides fundamental music theory abstractions:
//! - `TemperedPitch`: Represents an absolute frequency with a specific tuning and temperament
//! - Support for multiple temperaments: equal temperament (12-EDO) and Pythagorean

pub mod pitch;

// Flatten the public API for consumers
pub use pitch::{
    AbsolutePitch, TuningSystem, TemperamentSystem, TemperedPitch, StandardTuning, EDO12,
    Pythagorean, KeyCenter, CenterC, CenterG, CenterA,
};
