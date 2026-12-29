use std::ops::{Index, RangeFrom, RangeFull, RangeTo};
use std::slice::Iter;

use super::{Card, CardBitSet, RSPokerError, Suit, Value};

/// An ordered collection of playing cards backed by [`Vec<Card>`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct FlatHand(Vec<Card>);

impl FlatHand {
    /// Creates a new `FlatHand` preserving the supplied cards and their order.
    #[must_use]
    pub fn new_with_cards(cards: Vec<Card>) -> Self {
        Self(cards)
    }

    /// Parses consecutive two-character card notations into a sorted `FlatHand`.
    ///
    /// Rejects duplicate cards and malformed notation.
    pub fn new_from_str(s: &str) -> Result<Self, RSPokerError> {
        let mut seen = CardBitSet::new();
        let mut cards = Vec::new();
        let mut chars = s.chars();

        while let Some(v_char) = chars.next() {
            let s_char = chars.next().ok_or(RSPokerError::TooFewChars)?;
            let value = Value::try_from(v_char)?;
            let suit = Suit::try_from(s_char)?;
            let card = Card::new(value, suit);

            if seen.contains(card) {
                return Err(RSPokerError::DuplicateCardInHand(card));
            }
            seen.insert(card);
            cards.push(card);
        }

        cards.sort();
        Ok(Self(cards))
    }

    /// Appends a card to the end of the hand without duplicate checking.
    pub fn push(&mut self, card: Card) {
        self.0.push(card);
    }

    /// Shortens the hand, keeping the first `len` cards and dropping the rest.
    pub fn truncate(&mut self, len: usize) {
        self.0.truncate(len);
    }

    /// Returns the number of cards currently in the hand.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Reports whether the hand contains no cards.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns an iterator over the cards in the hand in order.
    pub fn iter(&self) -> Iter<'_, Card> {
        self.0.iter()
    }
}

impl Extend<Card> for FlatHand {
    fn extend<T: IntoIterator<Item = Card>>(&mut self, iter: T) {
        self.0.extend(iter);
    }
}

impl Index<usize> for FlatHand {
    type Output = Card;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<RangeFull> for FlatHand {
    type Output = [Card];

    fn index(&self, index: RangeFull) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<RangeTo<usize>> for FlatHand {
    type Output = [Card];

    fn index(&self, index: RangeTo<usize>) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<RangeFrom<usize>> for FlatHand {
    type Output = [Card];

    fn index(&self, index: RangeFrom<usize>) -> &Self::Output {
        &self.0[index]
    }
}
