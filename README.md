# Chords

A Rust research library exploring the mathematical structure of music theory: continuous acoustic pitch, discrete notes, spelling, intervals and the roles that notes play in harmonic and scalar contexts.

**Maturity: Exploration.** The pitch and temperament layer is implemented; symbolic music theory is a design proposal. No stable API or complete chord engine is claimed.

## Why these distinctions matter

A frequency, a written note and the function of that note in a chord are different kinds of information. For example, C#4 and Db4 coincide in twelve-tone equal temperament, but are spelled differently and may behave differently in another tuning or harmonic context. The fifth of a diminished triad remains its fifth even though its interval above the root differs from the fifth of a major triad.

The objective is to model these distinctions explicitly in types, rather than let one integer or string stand for every concept. Conversions should say which information they discard and which musical assumptions they require.

## Implemented today: pitch and tuning

The [pitch module](src/pitch/) separates three concerns:

| Abstraction | Responsibility |
| --- | --- |
| `AbsolutePitch` | Interface for converting a pitch to and from physical frequency in Hz. |
| `TuningSystem` | Reference pitch and frequency, such as MIDI pitch 69 at 440 Hz. |
| `TemperamentSystem` | Mapping between pitch offsets and frequency ratios. |
| `TemperedPitch<T, M>` | Pitch coordinate parameterized by reference tuning and temperament. |

In equal divisions of the octave (EDO), a pitch displacement of d steps corresponds to the frequency ratio 2^(d/N), where N is the number of divisions per octave. The reference tuning fixes the absolute frequency scale. The implementation supplies `EDO12` and an extensible `EDOTemperament` trait.

```rust
use chords::{AbsolutePitch, TemperedPitch, StandardTuning, EDO12};
use chords::pitch::EDOTemperament;
use chords::TemperamentSystem;

type Pitch = TemperedPitch<StandardTuning, EDO12>;
let a4 = Pitch::new(69.0);
let c4 = Pitch::new(60.0);
assert!((a4.frequency() - 440.0).abs() < 1e-10);
assert!((c4.frequency() - 261.625565).abs() < 1e-5);
assert!((Pitch::from_frequency(880.0).pitch() - 81.0).abs() < 1e-10);

// A fractional pitch remains meaningful in equal temperament.
let microtone = Pitch::new(69.5);
assert!((microtone.frequency() - 440.0 * 2.0_f64.powf(0.5 / 12.0)).abs() < 1e-10);
assert_eq!(EDO12::PITCHES_PER_OCTAVE, 12.0);
assert!((EDO12::pitch_diff_to_frequency_ratio(7.0) - 2.0_f64.powf(7.0 / 12.0)).abs() < 1e-10);
```

The Pythagorean implementation uses a twelve-entry table of ratios derived from perfect fifths (3/2), with octave scaling. Its inverse chooses the nearest table entry.

```rust
use chords::{Pythagorean, CenterC, TemperamentSystem};

type P = Pythagorean<CenterC>;
assert!((P::pitch_diff_to_frequency_ratio(7.0) - 1.5).abs() < 1e-10);
assert!((P::pitch_diff_to_frequency_ratio(4.0) - 81.0 / 64.0).abs() < 1e-10);
```

These are tests of ratios relative to the reference, not proof of a key-dependent tuning implementation. The key-center type parameter exists but is not used in the current mapping. Fractional Pythagorean offsets are rounded, the octave boundary requires care, and nonpositive/nonfinite frequencies are not validated. The Pythagorean conversion is therefore not a continuous bijection.

## Aspirational API: symbolic music theory

The following is the intended conceptual model, not an implemented interface. Names are project-specific; music-theory terminology is not uniform across libraries.

| Concept | Information retained | Example |
| --- | --- | --- |
| Pitch | Continuous frequency or a coordinate in a specified tuning | 476 Hz |
| Note | Spelled tone and register | C#4 |
| Tone | Spelling, independent of octave | C# versus Db |
| Pitch class | Octave and enharmonic equivalence in a specified chromatic system | C# and Db map to 1 in 12-EDO |
| Interval | Directed difference between musical entities, with the appropriate spelling or chromatic information | C to E: major third |
| Chord degree | A structural role within a chord relative to its root | fifth of C diminished: Gb |
| Scale degree | A position relative to the tonic and scale model | fourth of C Ionian: F |

### Note and tone

A note is a discrete pitch-bearing symbol, separate from rhythmic duration. A possible representation is a spelled tone plus register. Interpreting the note as a frequency requires a tuning and a temperament; the note itself need not contain either. A tone abstracts away register while retaining spelling.

One proposed representation for tones is the infinite line of fifths, indexed by integers with C = 0, G = 1 and F = -1. C# = 7 and Db = -5 remain different. This preserves enharmonic distinctions that a twelve-element pitch-class space cannot recover.

### Pitch class and transposition

In the twelve-tone chromatic model, the quotient map from a line-of-fifths index k to a conventional pitch class is (7k) mod 12. This discards spelling but retains the chromatic class. Transposition acts on pitch classes; transposition equivalence of a whole sequence or set is a further quotient, not the definition of an individual pitch class. For example, C-D-E and A-B-C# have the same relative pattern but different absolute pitch classes.

### Intervals

A chromatic interval can be modeled as a signed number of steps; a spelled interval additionally needs diatonic displacement. An augmented unison and a minor second can have the same chromatic size but different spellings. Interval composition, inversion and transposition should preserve the information promised by their types.

### Chord and scale degrees

Degrees describe roles relative to a context, not merely distances. G is the fifth of a C major triad; Gb is the diminished fifth of a C diminished triad. Both occupy the fifth role. In a scale, the degree of a tone is interpreted relative to a tonic and a chosen scale pattern. A degree may carry an alteration, such as b5, separately from its ordinal position.

The longer [design research notes](Music%20Theory%20API%20Research.md) and the historical [src/old/](src/old/) experiments explore these distinctions further. Symbolic types, chord construction, scale construction and their algebraic laws still need design and implementation.

## Development

Use a Rust toolchain supporting edition 2024. From the checkout:

```sh
cargo test
cargo doc --open
```

The unit tests cover reference tuning, equal-temperament conversions and Pythagorean ratio examples. The examples above follow the current source signatures but were not executed as part of this documentation revision.

Related earlier explorations: [Chords (Python)](https://github.com/rcalsaverini/chords), [Euterpian](https://github.com/rcalsaverini/euterpian).

## License

The original source code and project documentation are licensed under the [Apache License 2.0](LICENSE). Third-party material, if any, retains its own terms.
