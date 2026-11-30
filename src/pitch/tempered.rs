use std::marker::PhantomData;
use super::absolute::AbsolutePitch;
use super::tuning::TuningSystem;
use super::temperament::TemperamentSystem;

/// A tempered pitch: an absolute frequency defined by a tuning system and temperament.
///
/// The pitch value is a continuous number that can represent frequencies
/// between discrete steps. It's generic over both the tuning system (which
/// defines the reference frequency) and the temperament system (which defines
/// the scale structure).
///
/// # Type Parameters
///
/// * `T` - The tuning system (defines base pitch and frequency)
/// * `M` - The temperament/scale system (defines pitch-to-frequency mapping)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemperedPitch<T: TuningSystem, M: TemperamentSystem> {
    /// Continuous pitch value in the temperament's units
    pitch: f64,
    _tuning: PhantomData<T>,
    _temperament: PhantomData<M>,
}

impl<T: TuningSystem, M: TemperamentSystem> TemperedPitch<T, M> {
    /// Creates a tempered pitch from a pitch value.
    ///
    /// # Arguments
    ///
    /// * `pitch` - The pitch value in the temperament's units
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use chords::pitch::{TemperedPitch, StandardTuning, EDO12};
    /// let a4 = TemperedPitch::<StandardTuning, EDO12>::new(69.0);
    /// ```
    pub fn new(pitch: f64) -> Self {
        Self {
            pitch,
            _tuning: PhantomData,
            _temperament: PhantomData,
        }
    }

    /// Creates a tempered pitch from a frequency in Hz.
    ///
    /// This performs the inverse calculation: given a frequency, determine
    /// what pitch value in this tuning/temperament system corresponds to it.
    ///
    /// # Arguments
    ///
    /// * `freq` - The frequency in Hz
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use chords::pitch::{TemperedPitch, StandardTuning, EDO12};
    /// let a440 = TemperedPitch::<StandardTuning, EDO12>::from_frequency(440.0);
    /// ```
    pub fn from_frequency_direct(freq: f64) -> Self {
        let ratio = freq / T::BASE_FREQUENCY;
        let pitch_diff = M::frequency_ratio_to_pitch_diff(ratio);
        Self::new(T::BASE_PITCH + pitch_diff)
    }

    /// Returns the raw pitch value
    pub fn pitch(&self) -> f64 {
        self.pitch
    }

    /// Converts to a frequency in Hz
    pub fn to_frequency(&self) -> f64 {
        let pitch_diff = self.pitch - T::BASE_PITCH;
        let ratio = M::pitch_diff_to_frequency_ratio(pitch_diff);
        T::BASE_FREQUENCY * ratio
    }
}

impl<T: TuningSystem, M: TemperamentSystem> AbsolutePitch for TemperedPitch<T, M> {
    fn frequency(&self) -> f64 {
        self.to_frequency()
    }

    fn from_frequency(freq: f64) -> Self {
        Self::from_frequency_direct(freq)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::{StandardTuning, EDO12, AbsolutePitch};

    #[test]
    fn test_new_pitch() {
        let pitch: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(69.0);
        assert_eq!(pitch.pitch(), 69.0);
    }

    #[test]
    fn test_to_frequency_a440() {
        let a4: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(69.0);
        let freq = a4.to_frequency();
        assert!((freq - 440.0).abs() < 0.01, "A4 should be 440 Hz");
    }

    #[test]
    fn test_to_frequency_c4() {
        let c4: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(60.0);
        let freq = c4.to_frequency();
        // C4 is 9 semitones below A4, so freq = 440 * 2^(-9/12)
        let expected = 440.0 * 2.0_f64.powf(-9.0 / 12.0);
        assert!((freq - expected).abs() < 0.01, "C4 should be approximately {}", expected);
    }

    #[test]
    fn test_from_frequency_a440() {
        let a4: TemperedPitch<StandardTuning, EDO12> = 
            AbsolutePitch::from_frequency(440.0);
        assert!((a4.pitch() - 69.0).abs() < 0.001, "440 Hz should be pitch 69");
    }

    #[test]
    fn test_bidirectional_conversion() {
        let original_pitch = 72.5;
        let temp_pitch: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(original_pitch);
        let freq = temp_pitch.to_frequency();
        let recovered: TemperedPitch<StandardTuning, EDO12> = AbsolutePitch::from_frequency(freq);
        assert!((recovered.pitch() - original_pitch).abs() < 1e-9, 
                "Pitch should round-trip through frequency");
    }

    #[test]
    fn test_frequency_method_from_trait() {
        let a4: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(69.0);
        let freq_direct = a4.to_frequency();
        let freq_trait = a4.frequency();
        assert_eq!(freq_direct, freq_trait, "frequency() and to_frequency() should match");
    }

    #[test]
    fn test_frequency_ratio_conversion() {
        let c4: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(60.0);
        let a4: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(69.0);
        
        let ratio = a4.to_frequency() / c4.to_frequency();
        let pitch_diff = a4.pitch() - c4.pitch();
        let expected_ratio = EDO12::pitch_diff_to_frequency_ratio(pitch_diff);
        
        assert!((ratio - expected_ratio).abs() < 1e-9,
                "Frequency ratio should match expected ratio from pitch difference");
    }

    #[test]
    fn test_octave_doubling() {
        let c4: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(60.0);
        let c5: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(72.0);
        
        let ratio = c5.to_frequency() / c4.to_frequency();
        assert!((ratio - 2.0).abs() < 1e-9, "An octave should double the frequency");
    }
}
