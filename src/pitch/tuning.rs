/// Trait for tuning systems.
///
/// Defines the reference frequency for a specific pitch value. This allows for
/// different tuning standards (e.g., A440, A432, etc.)
pub trait TuningSystem {
    /// The pitch value that serves as the reference (e.g., 69 for MIDI, A4)
    const BASE_PITCH: f64;
    /// The frequency in Hz that corresponds to the base pitch (e.g., 440.0 Hz)
    const BASE_FREQUENCY: f64;
}

/// Standard MIDI tuning (A4 = 440 Hz)
pub struct StandardTuning;
impl TuningSystem for StandardTuning {
    const BASE_PITCH: f64 = 69.0;  // MIDI A4
    const BASE_FREQUENCY: f64 = 440.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standard_tuning_constants() {
        assert_eq!(StandardTuning::BASE_PITCH, 69.0);
        assert_eq!(StandardTuning::BASE_FREQUENCY, 440.0);
    }
}
