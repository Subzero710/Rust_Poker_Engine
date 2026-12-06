use std::ops::{Index, Range, RangeFrom, RangeFull, RangeTo};

use super::{Card, Deck};

/// An ordered sequence of playing cards supporting direct indexing and sequential dealing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatDeck(Vec<Card>);

impl FlatDeck {
    /// Returns the number of cards currently stored in the deck.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Reports whether the deck contains no cards.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Appends a card to the end of the ordered deck.
    pub fn push(&mut self, card: Card) {
        self.0.push(card);
    }

    /// Removes and returns the card at the end of the ordered deck.
    pub fn deal(&mut self) -> Option<Card> {
        self.0.pop()
    }
}

impl From<Vec<Card>> for FlatDeck {
    fn from(cards: Vec<Card>) -> Self {
        Self(cards)
    }
}

impl From<Deck> for FlatDeck {
    fn from(deck: Deck) -> Self {
        Self(deck.into_iter().collect())
    }
}

impl Index<usize> for FlatDeck {
    type Output = Card;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<Range<usize>> for FlatDeck {
    type Output = [Card];

    fn index(&self, index: Range<usize>) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<RangeTo<usize>> for FlatDeck {
    type Output = [Card];

    fn index(&self, index: RangeTo<usize>) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<RangeFrom<usize>> for FlatDeck {
    type Output = [Card];

    fn index(&self, index: RangeFrom<usize>) -> &Self::Output {
        &self.0[index]
    }
}

impl Index<RangeFull> for FlatDeck {
    type Output = [Card];

    fn index(&self, index: RangeFull) -> &Self::Output {
        &self.0[index]
    }
}
