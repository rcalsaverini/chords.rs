//! Absolute pitch representations with support for different tuning systems and temperaments.

pub mod absolute;
pub mod temperament;
pub mod tempered;
pub mod tuning;
pub mod pythagorean;

// Flatten the public API
pub use absolute::AbsolutePitch;
pub use temperament::{TemperamentSystem, EDOTemperament, EDO12};
pub use tempered::TemperedPitch;
pub use tuning::{TuningSystem, StandardTuning};
pub use pythagorean::{Pythagorean, KeyCenter, CenterC, CenterG, CenterA};
