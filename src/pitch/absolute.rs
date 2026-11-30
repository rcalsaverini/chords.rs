/// Trait for absolute pitch representations.
///
/// This trait defines the common interface for all pitch types that represent
/// absolute frequencies in pitch space.
pub trait AbsolutePitch: Sized {
    /// Get the frequency in Hz
    fn frequency(&self) -> f64;

    /// Create a pitch from a frequency in Hz
    fn from_frequency(freq: f64) -> Self;
}

#[cfg(test)]
mod tests {
    // We'll test through concrete implementations in integration tests
    // rather than through this trait directly
}

