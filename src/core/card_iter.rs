use super::card_bit_set::pdep;
use super::{CardBitSet, FlatDeck};

/// An iterator over all distinct `k`-card combinations from a `CardBitSet`.
#[derive(Debug, Clone)]
pub struct CardIter {
    source_mask: u64,
    current: u64,
    limit: u64,
    done: bool,
}

impl CardIter {
    /// Creates a new iterator yielding every `k`-card combination from `cards`.
    #[must_use]
    pub fn new(cards: impl Into<CardBitSet>, k: usize) -> Self {
        let bitset = cards.into();
        let n = bitset.count();
        let source_mask = bitset.to_u64();

        if k > n {
            Self {
                source_mask,
                current: 0,
                limit: 0,
                done: true,
            }
        } else if k == 0 {
            Self {
                source_mask,
                current: 0,
                limit: 1,
                done: false,
            }
        } else {
            Self {
                source_mask,
                current: (1u64 << k) - 1,
                limit: 1u64 << n,
                done: false,
            }
        }
    }
}

impl Iterator for CardIter {
    type Item = CardBitSet;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done || self.current >= self.limit {
            return None;
        }

        let combo = CardBitSet::from_u64(pdep(self.current, self.source_mask));

        if self.current == 0 {
            self.done = true;
        } else {
            let c = self.current & self.current.wrapping_neg();
            let r = self.current + c;
            self.current = (((r ^ self.current) >> 2) / c) | r;
        }

        Some(combo)
    }
}

impl IntoIterator for &FlatDeck {
    type Item = CardBitSet;
    type IntoIter = CardIter;

    fn into_iter(self) -> Self::IntoIter {
        CardIter::new(self, 5)
    }
}
