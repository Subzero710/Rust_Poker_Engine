use std::ops::{BitAnd, BitAndAssign};

use super::{Card, CardBitSet, CardBitSetIter};

/// A unique collection of playing cards backed by [`CardBitSet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hand(CardBitSet);

impl Hand {
    /// Creates an empty hand.
    #[must_use]
    pub const fn new() -> Self {
        Self(CardBitSet::new())
    }

    /// Creates a hand containing every distinct card from `cards`.
    #[must_use]
    pub fn new_with_cards(cards: Vec<Card>) -> Self {
        Self(cards.into_iter().collect())
    }

    /// Reports whether `card` is currently present in the hand.
    #[must_use]
    pub fn contains(&self, card: &Card) -> bool {
        self.0.contains(*card)
    }

    /// Adds `card` to the hand.
    ///
    /// Returns `true` when the card was not previously present, or `false` when it was already
    /// present.
    pub fn insert(&mut self, card: Card) -> bool {
        if self.0.contains(card) {
            false
        } else {
            self.0.insert(card);
            true
        }
    }

    /// Removes `card` from the hand.
    ///
    /// Returns `true` when the card was present before removal, or `false` when it was already
    /// absent.
    pub fn remove(&mut self, card: &Card) -> bool {
        if self.0.contains(*card) {
            self.0.remove(*card);
            true
        } else {
            false
        }
    }

    /// Returns the number of unique cards currently contained in the hand.
    #[must_use]
    pub fn count(&self) -> usize {
        self.0.count()
    }

    /// Reports whether the hand contains no cards.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Removes every card from the hand.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Returns an iterator over the unique cards currently present in the hand.
    #[must_use]
    pub fn iter(&self) -> CardBitSetIter {
        self.0.into_iter()
    }
}

impl Default for Hand {
    fn default() -> Self {
        Self::new()
    }
}

impl Extend<Card> for Hand {
    fn extend<T: IntoIterator<Item = Card>>(&mut self, iter: T) {
        for card in iter {
            self.insert(card);
        }
    }
}

impl From<Hand> for CardBitSet {
    fn from(hand: Hand) -> Self {
        hand.0
    }
}

impl BitAnd for Hand {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitAndAssign for Hand {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}
