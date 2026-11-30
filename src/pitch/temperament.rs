/// Base trait for all temperament systems.
///
/// A temperament system defines how frequencies map to pitch values. The core
/// operation is converting a pitch difference to a frequency ratio.
pub trait TemperamentSystem: Sized {
    /// Convert a pitch difference to a frequency ratio.
    ///
    /// Given a distance in pitch steps, return the frequency ratio that
    /// corresponds to that distance. For example, in 12-tone equal temperament,
    /// a pitch difference of 1 (one semitone) corresponds to a ratio of 2^(1/12).
    ///
    /// # Arguments
    ///
    /// * `pitch_diff` - The difference in pitch values from a reference
    ///
    /// # Returns
    ///
    /// The frequency ratio as a multiplicative factor (e.g., 2.0 for an octave)
    fn pitch_diff_to_frequency_ratio(pitch_diff: f64) -> f64;

    /// Convert a frequency ratio back to a pitch difference.
    ///
    /// The inverse operation of `pitch_diff_to_frequency_ratio`.
    fn frequency_ratio_to_pitch_diff(ratio: f64) -> f64;
}

/// Trait for equal-division-of-octave (EDO) temperament systems.
///
/// EDO temperaments divide an octave into a fixed number of equal steps.
/// Examples: 12-EDO (standard Western music), 19-EDO, 31-EDO, etc.
pub trait EDOTemperament: TemperamentSystem {
    /// Number of equal divisions per octave (e.g., 12.0 for 12-tone equal temperament)
    const PITCHES_PER_OCTAVE: f64;
}

/// Implement the generic TemperamentSystem methods for any EDO system
impl<T: EDOTemperament> TemperamentSystem for T {
    fn pitch_diff_to_frequency_ratio(pitch_diff: f64) -> f64 {
        2.0_f64.powf(pitch_diff / Self::PITCHES_PER_OCTAVE)
    }

    fn frequency_ratio_to_pitch_diff(ratio: f64) -> f64 {
        Self::PITCHES_PER_OCTAVE * ratio.log2()
    }
}

/// 12-tone equal temperament
pub struct EDO12;
impl EDOTemperament for EDO12 {
    const PITCHES_PER_OCTAVE: f64 = 12.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edo12_constant() {
        assert_eq!(EDO12::PITCHES_PER_OCTAVE, 12.0);
    }

    #[test]
    fn test_pitch_diff_to_frequency_ratio_semitone() {
        // One semitone should be 2^(1/12) ≈ 1.05946
        let ratio = EDO12::pitch_diff_to_frequency_ratio(1.0);
        let expected = 2.0_f64.powf(1.0 / 12.0);
        assert!((ratio - expected).abs() < 1e-10);
    }

    #[test]
    fn test_pitch_diff_to_frequency_ratio_octave() {
        // 12 semitones should be 2.0 (one octave)
        let ratio = EDO12::pitch_diff_to_frequency_ratio(12.0);
        assert!((ratio - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_frequency_ratio_to_pitch_diff_octave() {
        // A ratio of 2.0 should be 12 semitones
        let pitch_diff = EDO12::frequency_ratio_to_pitch_diff(2.0);
        assert!((pitch_diff - 12.0).abs() < 1e-10);
    }

    #[test]
    fn test_bidirectional_conversion() {
        // Pitch diff -> ratio -> pitch diff should be identity
        let original_pitch_diff = 3.5;
        let ratio = EDO12::pitch_diff_to_frequency_ratio(original_pitch_diff);
        let recovered_pitch_diff = EDO12::frequency_ratio_to_pitch_diff(ratio);
        assert!((original_pitch_diff - recovered_pitch_diff).abs() < 1e-10);
    }
}
