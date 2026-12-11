use std::fmt;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not};

use rand::Rng;

use super::{Card, FlatDeck, Suit, Value};

pub(crate) const NUM_SUITS: usize = Suit::suits().len();
pub(crate) const NUM_VALUES: usize = Value::values().len();
pub(crate) const TOTAL_CARDS: usize = NUM_SUITS * NUM_VALUES;
pub(crate) const CARD_MASK: u64 = (1u64 << TOTAL_CARDS) - 1;

pub(crate) const fn pdep(mut source: u64, mut mask: u64) -> u64 {
    let mut result = 0u64;
    while mask != 0 {
        let lowest = mask.isolate_lowest_one();
        if (source & 1) != 0 {
            result |= lowest;
        }
        source >>= 1;
        mask ^= lowest;
    }
    result
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CardBitSet {
    bits: u64,
}

impl CardBitSet {
    #[must_use]
    pub const fn new() -> Self {
        Self { bits: 0 }
    }

    #[must_use]
    pub(crate) const fn from_u64(bits: u64) -> Self {
        Self {
            bits: bits & CARD_MASK,
        }
    }

    #[must_use]
    pub(crate) const fn to_u64(self) -> u64 {
        self.bits
    }

    pub fn insert(&mut self, card: Card) {
        let bit = u8::from(card);
        self.bits |= 1u64 << bit;
    }

    pub fn remove(&mut self, card: Card) {
        let bit = u8::from(card);
        self.bits &= !(1u64 << bit);
    }

    #[must_use]
    pub fn contains(&self, card: Card) -> bool {
        let bit = u8::from(card);
        (self.bits & (1u64 << bit)) != 0
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.bits.count_ones() as usize
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.bits == 0
    }

    pub fn clear(&mut self) {
        self.bits = 0;
    }

    pub fn sample_one<R: Rng>(&self, rng: &mut R) -> Option<Card> {
        let count = self.bits.count_ones();
        if count == 0 {
            None
        } else {
            let idx = rng.gen_range(0..count);
            let selected_bit = pdep(1u64 << idx, self.bits);
            let card_idx = selected_bit.trailing_zeros() as u8;
            Some(Card::from(card_idx))
        }
    }
}

impl Default for CardBitSet {
    fn default() -> Self {
        Self { bits: CARD_MASK }
    }
}

impl fmt::Debug for CardBitSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(*self).finish()
    }
}

#[derive(Debug, Clone)]
pub struct CardBitSetIter {
    bits: u64,
}

impl Iterator for CardBitSetIter {
    type Item = Card;

    fn next(&mut self) -> Option<Self::Item> {
        if self.bits == 0 {
            None
        } else {
            let bit_idx = self.bits.trailing_zeros() as u8;
            self.bits &= self.bits - 1;
            Some(Card::from(bit_idx))
        }
    }
}

impl IntoIterator for CardBitSet {
    type Item = Card;
    type IntoIter = CardBitSetIter;

    fn into_iter(self) -> Self::IntoIter {
        CardBitSetIter { bits: self.bits }
    }
}

impl FromIterator<Card> for CardBitSet {
    fn from_iter<I: IntoIterator<Item = Card>>(iter: I) -> Self {
        let mut set = Self::new();
        for card in iter {
            set.insert(card);
        }
        set
    }
}

impl BitOr for CardBitSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            bits: self.bits | rhs.bits,
        }
    }
}

impl BitOrAssign for CardBitSet {
    fn bitor_assign(&mut self, rhs: Self) {
        self.bits |= rhs.bits;
    }
}

impl BitOr<Card> for CardBitSet {
    type Output = Self;

    fn bitor(mut self, rhs: Card) -> Self::Output {
        self.insert(rhs);
        self
    }
}

impl BitOrAssign<Card> for CardBitSet {
    fn bitor_assign(&mut self, rhs: Card) {
        self.insert(rhs);
    }
}

impl BitAnd for CardBitSet {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self {
            bits: self.bits & rhs.bits,
        }
    }
}

impl BitAndAssign for CardBitSet {
    fn bitand_assign(&mut self, rhs: Self) {
        self.bits &= rhs.bits;
    }
}

impl BitXor for CardBitSet {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Self {
            bits: self.bits ^ rhs.bits,
        }
    }
}

impl BitXorAssign for CardBitSet {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.bits ^= rhs.bits;
    }
}

impl BitXor<Card> for CardBitSet {
    type Output = Self;

    fn bitxor(self, rhs: Card) -> Self::Output {
        let bit = 1u64 << u8::from(rhs);
        Self {
            bits: self.bits ^ bit,
        }
    }
}

impl BitXorAssign<Card> for CardBitSet {
    fn bitxor_assign(&mut self, rhs: Card) {
        let bit = 1u64 << u8::from(rhs);
        self.bits ^= bit;
    }
}

impl Not for CardBitSet {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self {
            bits: (!self.bits) & CARD_MASK,
        }
    }
}

impl From<FlatDeck> for CardBitSet {
    fn from(deck: FlatDeck) -> Self {
        deck[..].iter().copied().collect()
    }
}

impl From<&FlatDeck> for CardBitSet {
    fn from(deck: &FlatDeck) -> Self {
        deck[..].iter().copied().collect()
    }
}

impl From<CardBitSet> for FlatDeck {
    fn from(bitset: CardBitSet) -> Self {
        Self::from(bitset.into_iter().collect::<Vec<Card>>())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for CardBitSet {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_seq(*self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for CardBitSet {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let cards = Vec::<Card>::deserialize(deserializer)?;
        Ok(cards.into_iter().collect())
    }
}
