use std::fmt;

use super::eval::{CATEGORY_FIVE_MAX, CATEGORY_FIVE_MIN, RANK_FIVE_CARD_MIN, RANK_MAX};

const CATEGORY_SHIFT: u16 = 12;
const VALUE_MASK: u16 = (1 << CATEGORY_SHIFT) - 1;

/// High-level category of a poker hand rank ordered by ascending strength.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CoreRank {
    HighCard = 0,
    OnePair = 1,
    TwoPair = 2,
    ThreeOfAKind = 3,
    Straight = 4,
    Flush = 5,
    FullHouse = 6,
    FourOfAKind = 7,
    StraightFlush = 8,
}

impl CoreRank {
    #[must_use]
    pub const fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::HighCard,
            1 => Self::OnePair,
            2 => Self::TwoPair,
            3 => Self::ThreeOfAKind,
            4 => Self::Straight,
            5 => Self::Flush,
            6 => Self::FullHouse,
            7 => Self::FourOfAKind,
            8 => Self::StraightFlush,
            _ => panic!("invalid CoreRank category encoding"),
        }
    }

    /// Returns the weakest achievable five-card rank within this category.
    #[must_use]
    pub const fn minimum(self) -> Rank {
        Rank::from_raw(CATEGORY_FIVE_MIN[self as usize])
    }

    /// Returns the strongest achievable five-card rank within this category.
    #[must_use]
    pub const fn maximum(self) -> Rank {
        Rank::from_raw(CATEGORY_FIVE_MAX[self as usize])
    }
}

impl fmt::Display for CoreRank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::HighCard => "High Card",
            Self::OnePair => "One Pair",
            Self::TwoPair => "Two Pair",
            Self::ThreeOfAKind => "Three of a Kind",
            Self::Straight => "Straight",
            Self::Flush => "Flush",
            Self::FullHouse => "Full House",
            Self::FourOfAKind => "Four of a Kind",
            Self::StraightFlush => "Straight Flush",
        };
        f.write_str(label)
    }
}

impl From<Rank> for CoreRank {
    fn from(rank: Rank) -> Self {
        rank.category()
    }
}

/// Compact packed poker hand strength. Higher values represent stronger hands.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Rank(u16);

impl Rank {
    /// Strongest possible poker hand (royal flush).
    pub const MAX: Self = Self(RANK_MAX);
    /// Weakest valid five-card poker hand (7-5-4-3-2 offsuit).
    pub const FIVE_CARD_MIN: Self = Self(RANK_FIVE_CARD_MIN);

    pub const HIGH_CARD_MIN: Self = Self((CoreRank::HighCard as u16) << CATEGORY_SHIFT);
    pub const ONE_PAIR_MIN: Self = Self((CoreRank::OnePair as u16) << CATEGORY_SHIFT);
    pub const TWO_PAIR_MIN: Self = Self((CoreRank::TwoPair as u16) << CATEGORY_SHIFT);
    pub const THREE_OF_A_KIND_MIN: Self = Self((CoreRank::ThreeOfAKind as u16) << CATEGORY_SHIFT);
    pub const STRAIGHT_MIN: Self = Self((CoreRank::Straight as u16) << CATEGORY_SHIFT);
    pub const FLUSH_MIN: Self = Self((CoreRank::Flush as u16) << CATEGORY_SHIFT);
    pub const FULL_HOUSE_MIN: Self = Self((CoreRank::FullHouse as u16) << CATEGORY_SHIFT);
    pub const FOUR_OF_A_KIND_MIN: Self = Self((CoreRank::FourOfAKind as u16) << CATEGORY_SHIFT);
    pub const STRAIGHT_FLUSH_MIN: Self = Self((CoreRank::StraightFlush as u16) << CATEGORY_SHIFT);

    #[must_use]
    pub const fn from_raw(score: u16) -> Self {
        Self(score)
    }

    #[must_use]
    pub const fn to_raw(self) -> u16 {
        self.0
    }

    #[must_use]
    pub const fn category(self) -> CoreRank {
        CoreRank::from_u8((self.0 >> CATEGORY_SHIFT) as u8)
    }

    #[must_use]
    pub const fn value_bits(self) -> u16 {
        self.0 & VALUE_MASK
    }
}

impl From<Rank> for u16 {
    fn from(rank: Rank) -> Self {
        rank.to_raw()
    }
}

impl fmt::Debug for Rank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}({})", self.category(), self.value_bits())
    }
}

impl fmt::Display for Rank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.category())
    }
}
