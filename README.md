# Chords

A Rust exploration of musical pitch, tuning and temperament as distinct mathematical abstractions.

**Maturity: Exploration.** The implemented public API currently concerns pitches; the broader music theory API below is a design proposal.

## Implemented today

- `AbsolutePitch` and `TemperedPitch<T, M>` with conversions between pitch values and frequencies.
- Separate tuning and temperament traits, including standard tuning, 12-tone equal temperament and Pythagorean temperament.
- Unit tests for pitch conversions.

```rust
use chords::{TemperedPitch, StandardTuning, EDO12};
let a4 = TemperedPitch::<StandardTuning, EDO12>::new(69.0);
assert!((a4.to_frequency() - 440.0).abs() < 0.01);
```

Run `cargo test` with a Rust toolchain supporting edition 2024. Notes, intervals, chord degrees and scale degrees below are not presented as an implemented public API.

Related earlier explorations: [Chords (Python)](https://github.com/rcalsaverini/chords), [Euterpian](https://github.com/rcalsaverini/euterpian).

## Aspirational API

We want to distinguish between the following concepts often confused in music theory implementations:

- Pitch: these are the continuously infinite possible frequencies of physical sounds (e.g: 476Hz is a pitch)
- Note: these are one of the discrete frequencies used in our specific music theory (e.g.: C4 is a note)
- Tone: these are one of the discrete abstract notes used in as the basis for music theory under octave equivalence (e.g.: the notes C2, C3 and C4 all belong to the tone of C)
- Pitch Class: a step of abstraction above Tone. Given transposition equivalence and octave equivalente, notes are disrobed of any reference or key center and represented simply as abstract semitones above a given center. In this abstraction both the sequences C D E and A B C# could be written simply as 1 3 5, since
- Interval: if Pitch Classes are points, Intervals are vectors. They represent difference between two pitch classes. Unfortunately there are many systems of representation of intervals - as a number of semitones, with references to specific chord degrees or scale degrees (e.g., "a perfect fifth" or "a minor third"). We'll need to untangle this.
- Chord Degrees: these are specific roles a note might have in a chord. Unfortunately they share nomenclature that is confusing with the Interval and Scale Degrees. Example: a G can be "the fifth" in a C major chord. Here "fifth" is kind of a role played by G. A Gb in the chord of C diminished fulfills much of the same role. The same for E in the C major chord: it's "the third".
- Scale Degrees: In a C Ionian scale, the F is the 4th degree, the A is the 6th degree and so on. We could abuse this notation and say that Gb is the "flat 5th degree of C Ionian". We will represent, in this way, the degrees of C Ionian, for example, as:

| C | C# | Db | D | D# | Eb | E | E# | Fb | F | F# | Gb | G | G# | Ab | A | A# | Bb | B |
| 1 | #1 | b2 | 2 | #2 | b3 | 3 | #3 | b4 | 4 | #4 | b5 | 5 | #5 | b6 | 6 | #6 | b7 | 7 |


## Pitch

A good representation for Pitch derives from the MIDI standard:

$$p = p_0 + \Delta \log_2\left(\frac{f}{f_0}\right)$$

where $p_0$ denotes the base pitch number, $\Delta$ is the number of integral pitches per octave and B the frequency associated with the base pitch $p_0$. The specific choices for the MIDI standard are: $p_0 = 69$, $\Delta = 12$ and $f_0 = 440Hz$, giving us the pitch 69 for the A above middle C in the Stuttgart tuning (440Hz).

Our library should give flexibility for choosing custom parameters for the representation.

### Sketch API

```rust
// Temperament systems define pitch-to-frequency mappings
pub trait TemperamentSystem {
    fn pitch_diff_to_frequency_ratio(pitch_diff: f64) -> f64;
    fn frequency_ratio_to_pitch_diff(ratio: f64) -> f64;
}

// EDO (Equal Division of Octave) is a common temperament
pub trait EDOTemperament: TemperamentSystem {
    const PITCHES_PER_OCTAVE: f64;
}

pub struct EDO12;  // 12-tone equal temperament

// Key centers for temperaments that use them (e.g., Pythagorean)
pub trait KeyCenter {
    const CENTER_PITCH: f64;
}

pub struct CenterC;  // CENTER_PITCH = 60.0
pub struct CenterG;  // CENTER_PITCH = 67.0

pub struct Pythagorean<K: KeyCenter>;  // Pythagorean tuning around a key center

// Tuning systems define a reference pitch and frequency
pub trait TuningSystem {
    const BASE_PITCH: f64;
    const BASE_FREQUENCY: f64;
}

pub struct StandardTuning;  // A4 = 440 Hz

// AbsolutePitch: bidirectional conversion between pitch values and frequencies
pub trait AbsolutePitch: Sized {
    fn frequency(&self) -> f64;
    fn from_frequency(freq: f64) -> Self;
}

// TemperedPitch combines a tuning system and temperament
pub struct TemperedPitch<T: TuningSystem, M: TemperamentSystem> { /* ... */ }

impl<T: TuningSystem, M: TemperamentSystem> AbsolutePitch for TemperedPitch<T, M> { /* ... */ }

// Usage examples:
let a440_edo: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::from_frequency(440.0);
let c4_edo: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(60.0);

// Pythagorean temperament (note-perfect intervals, key-dependent tuning)
let e4_pyth: TemperedPitch<StandardTuning, Pythagorean<CenterC>> = TemperedPitch::new(64.0);
let g4_pyth: TemperedPitch<StandardTuning, Pythagorean<CenterC>> = TemperedPitch::new(67.0);

// In Pythagorean tuning centered on C, perfect intervals are exact:
// G/C = 3/2 = 1.5 (perfect fifth)
// E/C = 81/64 = 1.265625 (major third, different from 12-EDO)
```

## Note

## Tone 

## Pitch Class

## Interval

## Chord Degrees

## Scale Degrees