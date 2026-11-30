use chords::pitch::{TemperedPitch, StandardTuning, EDO12, Pythagorean, CenterC};

fn main() {
    println!("=== 12-Tone Equal Temperament (12-EDO) ===");
    
    // Create pitches using 12-EDO
    let c4_edo: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(60.0);
    let g4_edo: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(67.0);
    let e4_edo: TemperedPitch<StandardTuning, EDO12> = TemperedPitch::new(64.0);

    println!("C4 frequency: {:.4} Hz", c4_edo.to_frequency());
    println!("E4 frequency: {:.4} Hz", e4_edo.to_frequency());
    println!("G4 frequency: {:.4} Hz", g4_edo.to_frequency());
    println!("E4/C4 ratio (12-EDO): {:.6}", e4_edo.to_frequency() / c4_edo.to_frequency());
    println!("G4/C4 ratio (12-EDO): {:.6}", g4_edo.to_frequency() / c4_edo.to_frequency());

    println!("\n=== Pythagorean Temperament (key center: C) ===");
    
    // Create pitches using Pythagorean temperament in C
    let c4_pyth: TemperedPitch<StandardTuning, Pythagorean<CenterC>> = TemperedPitch::new(60.0);
    let g4_pyth: TemperedPitch<StandardTuning, Pythagorean<CenterC>> = TemperedPitch::new(67.0);
    let e4_pyth: TemperedPitch<StandardTuning, Pythagorean<CenterC>> = TemperedPitch::new(64.0);

    println!("C4 frequency: {:.4} Hz", c4_pyth.to_frequency());
    println!("E4 frequency: {:.4} Hz", e4_pyth.to_frequency());
    println!("G4 frequency: {:.4} Hz", g4_pyth.to_frequency());
    println!("E4/C4 ratio (Pythagorean): {:.6} (expected: 81/64 = 1.265625)", 
             e4_pyth.to_frequency() / c4_pyth.to_frequency());
    println!("G4/C4 ratio (Pythagorean): {:.6} (expected: 3/2 = 1.5)", 
             g4_pyth.to_frequency() / c4_pyth.to_frequency());
}