use super::TemperamentSystem;

/// Trait for key centers in temperament systems.
///
/// A key center represents the root pitch around which a temperament is defined.
/// For Pythagorean temperament, all interval ratios are defined relative to this center.
pub trait KeyCenter {
    /// The MIDI pitch integer (from the tuning system) that serves as the root
    const CENTER_PITCH: f64;
}

/// C (MIDI 60) as the key center
pub struct CenterC;
impl KeyCenter for CenterC {
    const CENTER_PITCH: f64 = 60.0;
}

/// G (MIDI 67) as the key center
pub struct CenterG;
impl KeyCenter for CenterG {
    const CENTER_PITCH: f64 = 67.0;
}

/// A (MIDI 69) as the key center
pub struct CenterA;
impl KeyCenter for CenterA {
    const CENTER_PITCH: f64 = 69.0;
}

/// Pythagorean temperament: intervals based on stacking perfect fifths (3/2 ratio).
///
/// Pythagorean temperament defines the 12 chromatic pitches as ratios derived from
/// the perfect fifth (3/2). All intervals are expressed as frequency ratios relative
/// to a key center pitch.
///
/// # Type Parameters
///
/// * `K` - The key center around which the Pythagorean intervals are defined
///
/// # Examples
///
/// ```ignore
/// use chords::pitch::{TemperedPitch, StandardTuning, Pythagorean, CenterC, AbsolutePitch};
/// 
/// // Pythagorean temperament in C
/// let c: TemperedPitch<StandardTuning, Pythagorean<CenterC>> = TemperedPitch::new(60.0);
/// let g: TemperedPitch<StandardTuning, Pythagorean<CenterC>> = TemperedPitch::new(67.0);
/// ```
pub struct Pythagorean<K: KeyCenter> {
    _key: std::marker::PhantomData<K>,
}

impl<K: KeyCenter> TemperamentSystem for Pythagorean<K> {
    fn pitch_diff_to_frequency_ratio(pitch_diff: f64) -> f64 {
        // Pythagorean ratios for each interval class (semitones from the root)
        // These are derived from stacking perfect fifths (3/2)
        const PYTHAGOREAN_RATIOS: [f64; 12] = [
            1.0,             // Unison (C)
            256.0 / 243.0,   // Augmented unison (C#)
            9.0 / 8.0,       // Major second (D)
            32.0 / 27.0,     // Diminished third (D#)
            81.0 / 64.0,     // Major third (E)
            4.0 / 3.0,       // Perfect fourth (F)
            729.0 / 512.0,   // Augmented fourth (F#)
            3.0 / 2.0,       // Perfect fifth (G)
            128.0 / 81.0,    // Diminished sixth (G#)
            27.0 / 16.0,     // Major sixth (A)
            16.0 / 9.0,      // Minor seventh (B♭)
            243.0 / 128.0,   // Major seventh (B)
        ];

        let octaves = (pitch_diff / 12.0).floor();
        let semitone_offset = pitch_diff - (octaves * 12.0);
        let semitone_index = semitone_offset.round() as usize % 12;

        PYTHAGOREAN_RATIOS[semitone_index] * 2.0_f64.powf(octaves)
    }

    fn frequency_ratio_to_pitch_diff(ratio: f64) -> f64 {
        // Find the nearest Pythagorean interval
        const PYTHAGOREAN_RATIOS: [f64; 12] = [
            1.0,
            256.0 / 243.0,
            9.0 / 8.0,
            32.0 / 27.0,
            81.0 / 64.0,
            4.0 / 3.0,
            729.0 / 512.0,
            3.0 / 2.0,
            128.0 / 81.0,
            27.0 / 16.0,
            16.0 / 9.0,
            243.0 / 128.0,
        ];

        // Normalize ratio to a single octave
        let mut normalized_ratio = ratio;
        let mut octaves = 0.0;
        while normalized_ratio >= 2.0 {
            normalized_ratio /= 2.0;
            octaves += 1.0;
        }
        while normalized_ratio < 1.0 {
            normalized_ratio *= 2.0;
            octaves -= 1.0;
        }

        // Find the closest Pythagorean ratio
        let mut closest_semitone = 0;
        let mut closest_diff = (normalized_ratio - PYTHAGOREAN_RATIOS[0]).abs();
        for (i, &ratio) in PYTHAGOREAN_RATIOS.iter().enumerate() {
            let diff = (normalized_ratio - ratio).abs();
            if diff < closest_diff {
                closest_diff = diff;
                closest_semitone = i;
            }
        }

        octaves * 12.0 + closest_semitone as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_center_pitches() {
        assert_eq!(CenterC::CENTER_PITCH, 60.0);
        assert_eq!(CenterG::CENTER_PITCH, 67.0);
        assert_eq!(CenterA::CENTER_PITCH, 69.0);
    }

    #[test]
    fn test_pythagorean_unison() {
        let ratio = Pythagorean::<CenterC>::pitch_diff_to_frequency_ratio(0.0);
        assert!((ratio - 1.0).abs() < 1e-10, "Unison should be ratio 1.0");
    }

    #[test]
    fn test_pythagorean_octave() {
        let ratio = Pythagorean::<CenterC>::pitch_diff_to_frequency_ratio(12.0);
        assert!((ratio - 2.0).abs() < 1e-10, "Octave should be ratio 2.0");
    }

    #[test]
    fn test_pythagorean_perfect_fifth() {
        let ratio = Pythagorean::<CenterC>::pitch_diff_to_frequency_ratio(7.0);
        assert!((ratio - 3.0 / 2.0).abs() < 1e-10, "Perfect fifth should be 3/2");
    }

    #[test]
    fn test_pythagorean_perfect_fourth() {
        let ratio = Pythagorean::<CenterC>::pitch_diff_to_frequency_ratio(5.0);
        assert!((ratio - 4.0 / 3.0).abs() < 1e-10, "Perfect fourth should be 4/3");
    }

    #[test]
    fn test_pythagorean_major_third() {
        let ratio = Pythagorean::<CenterC>::pitch_diff_to_frequency_ratio(4.0);
        assert!((ratio - 81.0 / 64.0).abs() < 1e-10, "Major third should be 81/64");
    }

    #[test]
    fn test_pythagorean_bidirectional_conversion() {
        let original_pitch_diff = 5.0;
        let ratio = Pythagorean::<CenterC>::pitch_diff_to_frequency_ratio(original_pitch_diff);
        let recovered_pitch_diff = Pythagorean::<CenterC>::frequency_ratio_to_pitch_diff(ratio);
        assert!((original_pitch_diff - recovered_pitch_diff).abs() < 1e-10);
    }

    #[test]
    fn test_pythagorean_different_key_centers() {
        // Pythagorean in C and G should produce the same ratios for the same pitch differences
        let ratio_c = Pythagorean::<CenterC>::pitch_diff_to_frequency_ratio(7.0);
        let ratio_g = Pythagorean::<CenterG>::pitch_diff_to_frequency_ratio(7.0);
        assert_eq!(ratio_c, ratio_g, "Ratios should be the same regardless of key center");
    }
}
