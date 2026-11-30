use std::ops::{Add, Sub};
use crate::Interval;

/// Represents an absolute pitch class within a single octave.
///
/// A `Pitch` is the "point" in pitch space: a concrete note name or frequency
/// within the chromatic scale [0, 11]. It's not tied to a specific octave,
/// but represents its position within any octave.
///
/// Pitch values map to notes as follows (C = 0):
/// - 0: C
/// - 1: C#/Db
/// - 2: D
/// - 3: D#/Eb
/// - 4: E
/// - 5: F
/// - 6: F#/Gb
/// - 7: G
/// - 8: G#/Ab
/// - 9: A
/// - 10: A#/Bb
/// - 11: B
///
/// # Examples
///
/// ```
/// use chords::Pitch;
/// let c = Pitch::new(0);    // C
/// let e = Pitch::new(4);    // E (major third above C)
/// let g = Pitch::new(7);    // G (perfect fifth above C)
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pitch(u8);

impl Pitch {
    /// Creates a new pitch, automatically wrapping values modulo 12.
    ///
    /// This is the "permissive" constructor that normalizes any input value
    /// into the valid chromatic range [0, 11] by wrapping around the octave.
    ///
    /// # Arguments
    ///
    /// * `val` - The pitch value (may exceed 11 or be >= 12)
    ///
    /// # Examples
    ///
    /// ```
    /// use chords::Pitch;
    /// let p = Pitch::new(4);      // E
    /// let p2 = Pitch::new(16);    // 16 % 12 = 4 (also E, one octave higher)
    /// assert_eq!(p, p2);
    /// ```
    pub fn new(val: u8) -> Self {
        Self(val % 12)
    }

    /// Attempts to create a new pitch with strict bounds checking.
    ///
    /// This is the "strict" constructor that only accepts values in the valid
    /// chromatic range [0, 11] and returns an error otherwise.
    ///
    /// # Arguments
    ///
    /// * `val` - The pitch value (must be < 12)
    ///
    /// # Returns
    ///
    /// `Ok(Pitch)` if val < 12, otherwise `Err` with an error message
    ///
    /// # Examples
    ///
    /// ```
    /// use chords::Pitch;
    /// assert!(Pitch::try_new(7).is_ok());    // G is valid
    /// assert!(Pitch::try_new(12).is_err());  // Out of range
    /// ```
    pub fn try_new(val: u8) -> Result<Self, &'static str> {
        if val < 12 {
            Ok(Self(val))
        } else {
            Err("Pitch class out of bounds")
        }
    }

    /// Returns the raw pitch value in semitones.
    ///
    /// # Returns
    ///
    /// The pitch as a value between 0 and 11 (inclusive)
    ///
    /// # Examples
    ///
    /// ```
    /// use chords::Pitch;
    /// let g = Pitch::new(7);
    /// assert_eq!(g.get(), 7);
    /// ```
    pub fn get(&self) -> u8 {
        self.0
    }
}

/// Transposing a pitch up by an interval.
///
/// This operation adds an interval (a distance) to a pitch, moving it up
/// in pitch space. The result wraps around at the octave boundary.
///
/// # Examples
///
/// ```
/// use chords::{Pitch, Interval};
/// let c = Pitch::new(0);
/// let perfect_fifth = Interval::new(7);
/// let g = c + perfect_fifth;
/// assert_eq!(g.get(), 7);  // C up a perfect 5th = G
/// ```
impl Add<Interval> for Pitch {
    type Output = Pitch;
    fn add(self, rhs: Interval) -> Self::Output {
        Pitch::new((self.0 + rhs.get()) % 12)
    }
}

/// Transposing a pitch down by an interval.
///
/// This operation subtracts an interval (a distance) from a pitch, moving it down
/// in pitch space. The result wraps around at the octave boundary (preventing underflow).
///
/// # Examples
///
/// ```
/// use chords::{Pitch, Interval};
/// let c = Pitch::new(0);
/// let minor_third = Interval::new(3);
/// let a = c - minor_third;
/// assert_eq!(a.get(), 9);  // C down a minor 3rd = A
/// ```
impl Sub<Interval> for Pitch {
    type Output = Pitch;
    fn sub(self, rhs: Interval) -> Self::Output {
        // Adding 12 prevents underflow panic before modulo
        Pitch::new((self.0 + 12 - rhs.get()) % 12)
    }
}

/// Computing the interval between two pitches.
///
/// Subtracting two pitches gives you the upward interval from the right operand
/// to the left operand. In other words, `higher - lower` gives you the interval
/// to transpose `lower` up to reach `higher`.
///
/// # Examples
///
/// ```
/// use chords::{Pitch, Interval};
/// let c = Pitch::new(0);
/// let g = Pitch::new(7);
/// let distance = g - c;
/// assert_eq!(distance.get(), 7);  // Distance from C up to G is a perfect 5th
///
/// // Order matters! Going backwards wraps around
/// let distance_wrap = c - g;
/// assert_eq!(distance_wrap.get(), 5);  // Distance from G up to C is a perfect 4th
/// ```
impl Sub<Pitch> for Pitch {
    type Output = Interval;
    fn sub(self, rhs: Pitch) -> Self::Output {
        // E.g., G (7) - C (0) = Perfect 5th (7)
        Interval::from_raw((self.0 + 12 - rhs.0) % 12)
    }
}
