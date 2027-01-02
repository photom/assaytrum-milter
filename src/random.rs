//! Numbers and texts for property tests.

/// A generator (xorshift64) that gives the same numbers in each run.
pub(crate) struct Random(u64);

impl Random {
    /// The generator that starts from `seed`, which isn't 0.
    pub(crate) fn new(seed: u64) -> Random {
        Random(seed)
    }

    /// The next value below `end`.
    pub(crate) fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 32).unwrap() % end
    }

    /// A text of 1 to `limit` characters from `characters`.
    pub(crate) fn text(&mut self, characters: &[u8], limit: usize) -> String {
        let mut text = String::new();
        for _ in 0..=self.below(limit) {
            text.push(char::from(characters[self.below(characters.len())]));
        }
        text
    }

    /// `N` bytes.
    pub(crate) fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut bytes = [0; N];
        for byte in &mut bytes {
            *byte = u8::try_from(self.below(256)).unwrap();
        }
        bytes
    }
}
