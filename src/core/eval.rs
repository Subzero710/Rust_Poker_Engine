use std::ops::AddAssign;

use super::{Card, CardBitSet, FlatDeck, FlatHand, Hand, Rank};

include!(concat!(env!("OUT_DIR"), "/eval_tables.rs"));

/// Incremental evaluator accumulating up to 7 unique cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SevenCardAccum {
    key: u64,
    mask: u64,
}

impl SevenCardAccum {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            key: DEFAULT_KEY,
            mask: 0,
        }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.mask.count_ones() as usize
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.mask == 0
    }

    pub fn add(&mut self, card: Card) {
        assert!(
            self.mask.count_ones() < 7,
            "cannot evaluate more than 7 cards"
        );
        let idx = usize::from(u8::from(card));
        let card_bit = CARDS_MASK[idx];
        assert!(self.mask & card_bit == 0, "duplicate card added: {card}");
        self.mask |= card_bit;
        self.key += CARDS_KEY[idx];
    }

    #[must_use]
    pub fn rank(&self) -> Rank {
        let flush_bits = self.key & FLUSH_CHECK_MASK;
        if flush_bits != 0 {
            let suit_nibble = (flush_bits.trailing_zeros() - SUIT_SHIFT) / 4;
            let flush_mask = ((self.mask >> (suit_nibble * 13)) & 0x1FFF) as usize;
            return Rank::from_raw(FLUSH_LOOKUP[flush_mask]);
        }

        let rank_key = (self.key & 0x0000_FFFF_FFFF_FFFF) as usize;
        let row = rank_key >> PERF_HASH_SHIFT;
        let col = rank_key & PERF_HASH_COL_MASK;
        let pos = ROW_OFFSETS[row] as usize + col;
        Rank::from_raw(LOOKUP[pos])
    }
}

impl Default for SevenCardAccum {
    fn default() -> Self {
        Self::new()
    }
}

impl std::ops::Add<Card> for SevenCardAccum {
    type Output = Self;

    fn add(mut self, rhs: Card) -> Self::Output {
        Self::add(&mut self, rhs);
        self
    }
}

impl AddAssign<Card> for SevenCardAccum {
    fn add_assign(&mut self, rhs: Card) {
        Self::add(self, rhs);
    }
}

/// Trait for card containers that can be evaluated to a [`Rank`].
pub trait Rankable {
    fn rank(&self) -> Rank;
}

impl Rankable for SevenCardAccum {
    fn rank(&self) -> Rank {
        SevenCardAccum::rank(self)
    }
}

impl Rankable for CardBitSet {
    fn rank(&self) -> Rank {
        let mut accum = SevenCardAccum::new();
        for card in *self {
            accum += card;
        }
        accum.rank()
    }
}

impl Rankable for Hand {
    fn rank(&self) -> Rank {
        CardBitSet::from(*self).rank()
    }
}

impl Rankable for FlatHand {
    fn rank(&self) -> Rank {
        <[Card] as Rankable>::rank(&self[..])
    }
}

impl Rankable for FlatDeck {
    fn rank(&self) -> Rank {
        <[Card] as Rankable>::rank(&self[..])
    }
}

impl Rankable for Vec<Card> {
    fn rank(&self) -> Rank {
        <[Card] as Rankable>::rank(self.as_slice())
    }
}

impl Rankable for [Card] {
    fn rank(&self) -> Rank {
        let mut accum = SevenCardAccum::new();
        for &card in self {
            accum += card;
        }
        accum.rank()
    }
}

impl Rankable for &[Card] {
    fn rank(&self) -> Rank {
        <[Card] as Rankable>::rank(self)
    }
}
