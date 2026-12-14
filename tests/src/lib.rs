//! Utilities shared by tests and benchmarks

use rand::RngCore;

/// RNG wrapper that counts amount of bytes requested from the underlying RNG
pub struct CountingRng<R> {
    rng: R,
    /// Total amount of bytes requested from the underlying RNG
    pub bytes_read: u64,
}

impl<R: RngCore> CountingRng<R> {
    pub fn new(rng: R) -> Self {
        Self { rng, bytes_read: 0 }
    }

    /// Resets the counter to zero
    pub fn reset(&mut self) {
        self.bytes_read = 0;
    }

    fn count(&mut self, bytes: usize) {
        self.bytes_read += bytes as u64;
    }
}

impl<R: RngCore> RngCore for CountingRng<R> {
    fn next_u32(&mut self) -> u32 {
        self.count(4);
        self.rng.next_u32()
    }
    fn next_u64(&mut self) -> u64 {
        self.count(8);
        self.rng.next_u64()
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.count(dest.len());
        self.rng.fill_bytes(dest)
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
        self.count(dest.len());
        self.rng.try_fill_bytes(dest)
    }
}
