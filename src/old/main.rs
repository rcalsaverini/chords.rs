use chords::{Pitch, Interval};

fn main() {
    // 1. Define some basic notes (C = 0, E = 4, G = 7)
    let c = Pitch::new(0);
    let g = Pitch::new(7);

    // 2. Define some intervals
    let maj3 = Interval::new(4);
    let min3 = Interval::new(3);
    let p5 = Interval::new(7);

    println!("--- Transposition ---");
    // Pitch + Interval = Pitch
    let transposed_up = c + p5;
    println!("C (0) + Perfect 5th (7) = {:?}", transposed_up); // Pitch(7)

    // Pitch - Interval = Pitch
    let transposed_down = c - min3;
    println!("C (0) - Minor 3rd (3) = {:?}", transposed_down); // Pitch(9) -> A

    println!("\n--- Calculating Distance ---");
    // Pitch - Pitch = Interval
    let distance_up = g - c;
    println!("Distance from C up to G: {:?}", distance_up); // Interval(7) -> Perfect 5th

    // Order matters! Distance from G wrapping around to C
    let distance_wrap = c - g;
    println!("Distance from G up to C: {:?}", distance_wrap); // Interval(5) -> Perfect 4th

    println!("\n--- Stacking Intervals ---");
    // Interval + Interval = Interval
    let stacked = maj3 + min3;
    println!("Major 3rd (4) + Minor 3rd (3) = {:?}", stacked); // Interval(7) -> Perfect 5th

    // Interval + u8 (Your requested convenience trait)
    let raw_add = maj3 + 8;
    println!("Interval(4) + raw u8(8) = {:?}", raw_add); // Interval(0) -> Octave wrap
}