use std::ops::Add;

/// Represents a musical interval (the "differential" or vector between two pitches).
///
/// An `Interval` represents the distance between two notes in semitones within
/// a single octave (0-11). It's the "vector" concept: how much to move in pitch space.
///
/// # Examples
///
/// ```
/// use chords::Interval;
/// let major_third = Interval::new(4);
/// let perfect_fifth = Interval::new(7);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Interval(u8);

impl Interval {
    /// Creates a new interval, automatically wrapping values modulo 12.
    ///
    /// This is the "permissive" constructor that normalizes any input value
    /// into the valid range [0, 11] by wrapping around the octave.
    ///
    /// # Arguments
    ///
    /// * `val` - The interval value in semitones (may exceed 11)
    ///
    /// # Examples
    ///
    /// ```
    /// use chords::Interval;
    /// let i = Interval::new(4);      // Major third
    /// let i2 = Interval::new(16);    // 16 % 12 = 4 (also a major third)
    /// assert_eq!(i, i2);
    /// ```
    pub fn new(val: u8) -> Self {
        Self(val % 12)
    }

    /// Attempts to create a new interval with strict bounds checking.
    ///
    /// This is the "strict" constructor that only accepts values in the valid
    /// range [0, 11] and returns an error otherwise.
    ///
    /// # Arguments
    ///
    /// * `val` - The interval value in semitones (must be < 12)
    ///
    /// # Returns
    ///
    /// `Ok(Interval)` if val < 12, otherwise `Err` with an error message
    ///
    /// # Examples
    ///
    /// ```
    /// use chords::Interval;
    /// assert!(Interval::try_new(7).is_ok());
    /// assert!(Interval::try_new(12).is_err());
    /// ```
    pub fn try_new(val: u8) -> Result<Self, &'static str> {
        if val < 12 {
            Ok(Self(val))
        } else {
            Err("Interval out of bounds")
        }
    }

    /// Returns the raw interval value in semitones.
    ///
    /// # Returns
    ///
    /// The interval as a value between 0 and 11 (inclusive)
    ///
    /// # Examples
    ///
    /// ```
    /// use chords::Interval;
    /// let i = Interval::new(7);
    /// assert_eq!(i.get(), 7);
    /// ```
    pub fn get(&self) -> u8 {
        self.0
    }

    /// Internal constructor for creating an interval from a pre-validated raw value.
    ///
    /// This is used internally when we already know the value is in [0, 11].
    /// The value must be < 12, otherwise the abstraction breaks.
    #[inline]
    pub(crate) fn from_raw(val: u8) -> Self {
        debug_assert!(val < 12, "Interval::from_raw called with val >= 12");
        Self(val)
    }
}

/// Adding two intervals stacks them together.
///
/// When you add two intervals, you're combining their semitone distances.
/// The result wraps around at 12 semitones (one octave).
///
/// # Examples
///
/// ```
/// use chords::Interval;
/// let major_third = Interval::new(4);
/// let minor_third = Interval::new(3);
/// let result = major_third + minor_third;
/// assert_eq!(result.get(), 7); // Major 3rd + Minor 3rd = Perfect 5th
/// ```
impl Add<Interval> for Interval {
    type Output = Interval;
    fn add(self, rhs: Interval) -> Self::Output {
        Interval((self.0 + rhs.0) % 12)
    }
}

/// Adding a raw u8 to an interval for convenience.
///
/// This is a convenience operation that treats a u8 as an interval
/// and adds it to an existing interval.
///
/// # Examples
///
/// ```
/// use chords::Interval;
/// let major_third = Interval::new(4);
/// let result = major_third + 8;
/// assert_eq!(result.get(), 0); // Wraps around: (4 + 8) % 12 = 0
/// ```
impl Add<u8> for Interval {
    type Output = Self;
    fn add(self, rhs: u8) -> Self::Output {
        Self((self.0 + rhs) % 12)
    }
}

