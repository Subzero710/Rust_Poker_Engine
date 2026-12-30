//! Hand ranking: turning cards into a comparable [`Rank`].
//!
//! A [`Rank`] is the score produced by the perfect-hash evaluator whose lookup
//! tables are generated in `build.rs` (read that file's header for the full
//! algorithm). This module is the public face of that evaluator: the [`Rank`]
//! and [`CoreRank`] types that wrap a score, the [`Rankable`] trait that ranks a
//! hand, and [`SevenCardAccum`] for ranking many hands that share cards.
//!
//! # The score
//!
//! A `Rank` is a single `u16` laid out as `(category << 12) | subrank`:
//!
//! ```text
//! bit: 15 .. 12 | 11 ........ 0
//!      category | subrank
//!      (1..=9)  | (0..=4095)
//! ```
//!
//! `category` is the hand class (1 = high card up to 9 = straight flush) and
//! `subrank` breaks ties within a class. Because the category sits in the high
//! bits, a plain `u16` comparison yields the correct poker ordering, and every
//! distinct five-card hand collapses onto one of exactly 7462 scores. The
//! `build.rs` header explains where that 7462 comes from and how a hand is
//! mapped onto its score.
//!
//! # Ranking a hand
//!
//! You implement nothing yourself: [`Rankable`] is implemented for the common
//! card containers ([`FlatHand`], [`Hand`], [`CardBitSet`], `Vec<Card>`,
//! `[Card]`, `&[Card]`). Call [`rank`](Rankable::rank) to get the best
//! five-card `Rank`, whether the container holds five, seven, or anything in
//! between. For hot loops that rank many hands sharing a common prefix, reach
//! for [`SevenCardAccum`].

use super::{Card, CardBitSet, FlatHand, Hand, eval};

/// A packed, comparable poker hand rank.
///
/// Wraps the evaluator's `u16` score `(category << 12) | subrank` (see the
/// module docs). Higher is better, and because the category occupies the high
/// bits, ordering is a single `u16` comparison. Serializes transparently as that
/// bare `u16`.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Hash, Copy)]
#[repr(transparent)]
pub struct Rank(u16);

/// Category band shift: `value >> CATEGORY_SHIFT` is the category.
const CATEGORY_SHIFT: u32 = 12;

impl Rank {
    /// Construct from a raw evaluator score. Crate-internal; the evaluator is
    /// the only producer.
    #[inline]
    pub(crate) const fn from_score(score: u16) -> Self {
        Self::from_raw(score)
    }

    /// The strongest possible rank: a royal flush.
    ///
    /// Because more cards can only improve a hand, this is the maximum over
    /// hands of any supported size, and equals the `rank()` of any ace-high
    /// straight flush. Use it as a reference constant, e.g. to detect a royal
    /// flush by equality:
    ///
    /// ```
    /// use rust_poker_engine::core::{FlatHand, Rank, Rankable};
    /// let royal = FlatHand::new_from_str("AsKsQsJsTs").unwrap().rank();
    /// assert_eq!(royal, Rank::MAX);
    /// ```
    pub const MAX: Rank = CoreRank::StraightFlush.maximum();

    /// The weakest five-card poker hand (seven-high: 7-5-4-3-2).
    ///
    /// This is not the smallest `Rank` that can exist, which is why it is not
    /// called `MIN`. [`rank`](Rankable::rank) accepts 2 to 7 cards, and 3552 of
    /// the shorter hands score below this one. Seeding a running maximum with
    /// it, or asserting `rank >= FIVE_CARD_MIN`, is only correct when every hand
    /// has five cards. [`Rank::HIGH_CARD_MIN`] sits at subrank 0 and is below
    /// every real hand of any size, so use that when you need a floor.
    ///
    /// ```
    /// use rust_poker_engine::core::{FlatHand, Rank, Rankable};
    /// let worst = FlatHand::new_from_str("7c5s4h3d2c").unwrap().rank();
    /// assert_eq!(worst, Rank::FIVE_CARD_MIN);
    /// // A two-card hand can rank below it.
    /// let deuce = FlatHand::new_from_str("3d2c").unwrap().rank();
    /// assert!(deuce < Rank::FIVE_CARD_MIN);
    /// assert!(deuce >= Rank::HIGH_CARD_MIN);
    /// ```
    pub const FIVE_CARD_MIN: Rank = CoreRank::HighCard.minimum();

    /// Construct a `Rank` from its raw packed score.
    ///
    /// This is the escape hatch for round-tripping a score you obtained from
    /// [`to_raw`](Rank::to_raw) (or the transparent `serde` `u16`). The score is
    /// opaque: the evaluator's perfect hash assigns the sub-rank bits, so a
    /// value you invent yourself may not correspond to any real hand and may
    /// order in surprising ways. Prefer [`rank`](Rankable::rank), the
    /// [`Rank::FIVE_CARD_MIN`]/[`Rank::MAX`] anchors, or [`CoreRank::minimum`]/
    /// [`CoreRank::maximum`] whenever you can.
    ///
    /// The category bits must be in `1..=9`. A score with category 0 or
    /// `10..=15` is not a hand; `from_raw(0)` is the easy way to get one, as is
    /// a zeroed struct field or a `u16` column that defaulted.
    /// [`category`](Rank::category) reports such a score as
    /// [`CoreRank::StraightFlush`] even though it orders below every real hand.
    /// Debug builds assert on it, release builds do not.
    #[inline]
    #[must_use]
    pub const fn from_raw(score: u16) -> Self {
        Rank(score)
    }

    /// The raw packed score backing this rank (the same `u16` it serializes as).
    #[inline]
    #[must_use]
    pub const fn to_raw(self) -> u16 {
        self.0
    }

    /// Lowest possible value in each category band, for range comparisons.
    pub const HIGH_CARD_MIN: Rank = Rank(1 << CATEGORY_SHIFT);
    pub const ONE_PAIR_MIN: Rank = Rank(2 << CATEGORY_SHIFT);
    pub const TWO_PAIR_MIN: Rank = Rank(3 << CATEGORY_SHIFT);
    pub const THREE_OF_A_KIND_MIN: Rank = Rank(4 << CATEGORY_SHIFT);
    pub const STRAIGHT_MIN: Rank = Rank(5 << CATEGORY_SHIFT);
    pub const FLUSH_MIN: Rank = Rank(6 << CATEGORY_SHIFT);
    pub const FULL_HOUSE_MIN: Rank = Rank(7 << CATEGORY_SHIFT);
    pub const FOUR_OF_A_KIND_MIN: Rank = Rank(8 << CATEGORY_SHIFT);
    pub const STRAIGHT_FLUSH_MIN: Rank = Rank(9 << CATEGORY_SHIFT);

    /// The hand category, kicker detail stripped.
    ///
    /// Every score the evaluator produces has category bits in `1..=9`. A score
    /// built by hand through [`from_raw`](Rank::from_raw) may not, and there is
    /// no variant for category 0 or `10..=15`, so those report as
    /// [`CoreRank::StraightFlush`] despite ordering below every real hand.
    /// `Rank::from_raw(0).category()` is the case to watch for. Debug builds
    /// assert on it instead.
    #[inline]
    #[must_use]
    pub const fn category(self) -> CoreRank {
        debug_assert!(
            self.0 >> CATEGORY_SHIFT >= 1 && self.0 >> CATEGORY_SHIFT <= 9,
            "Rank category bits outside 1..=9: not a hand the evaluator can produce"
        );
        match self.0 >> CATEGORY_SHIFT {
            1 => CoreRank::HighCard,
            2 => CoreRank::OnePair,
            3 => CoreRank::TwoPair,
            4 => CoreRank::ThreeOfAKind,
            5 => CoreRank::Straight,
            6 => CoreRank::Flush,
            7 => CoreRank::FullHouse,
            8 => CoreRank::FourOfAKind,
            // 9 is StraightFlush; values outside 1..=9 only arise from a
            // malformed deserialize and fall here.
            _ => CoreRank::StraightFlush,
        }
    }

    /// The dense sub-rank within the category (low 12 bits).
    #[inline]
    #[must_use]
    pub const fn value_bits(self) -> u16 {
        self.0 & ((1 << CATEGORY_SHIFT) - 1)
    }
}

impl From<Rank> for u16 {
    /// The raw packed score. Lossless; the inverse of [`Rank::from_raw`].
    fn from(rank: Rank) -> Self {
        rank.0
    }
}

impl std::fmt::Debug for Rank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}({})", self.category(), self.value_bits())
    }
}

/// High-level category of a poker hand, ordered from weakest to strongest.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Hash, Copy)]
pub enum CoreRank {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
}

impl CoreRank {
    /// The weakest five-card hand in this category, as a concrete [`Rank`].
    ///
    /// The categories are ordered and their real five-card rank ranges are
    /// disjoint, so `category.minimum() ..= category.maximum()` is the inclusive
    /// band of real five-card ranks in the category, and for a five-card `rank`,
    /// `rank >= category.minimum()` reads as "this category or better".
    ///
    /// That bound is five-card-specific. [`rank`](Rankable::rank) accepts 2–7
    /// cards, and a shorter hand can score *below* its category's five-card
    /// minimum: a two-card pair, for instance, ranks below
    /// `CoreRank::OnePair.minimum()` while still being in the `OnePair`
    /// category. For a size-agnostic "this category or better" test, compare
    /// [`rank.category()`](Rank::category) directly, or use the band-floor
    /// constants [`Rank::ONE_PAIR_MIN`] and friends (which sit at subrank 0,
    /// below every real hand of the category regardless of card count).
    ///
    /// ```
    /// use rust_poker_engine::core::{CoreRank, FlatHand, Rankable};
    /// let flush = FlatHand::new_from_str("Ad8d9dTd5d").unwrap().rank();
    /// assert!(flush >= CoreRank::Flush.minimum());
    /// assert!(flush <= CoreRank::Flush.maximum());
    /// ```
    #[must_use]
    pub const fn minimum(self) -> Rank {
        let (category, subrank) = match self {
            Self::HighCard => (1, 47),
            Self::OnePair => (2, 8),
            Self::TwoPair => (3, 2),
            Self::ThreeOfAKind => (4, 4),
            Self::Straight => (5, 1),
            Self::Flush => (6, 1),
            Self::FullHouse => (7, 1),
            Self::FourOfAKind => (8, 2),
            Self::StraightFlush => (9, 1),
        };
        Rank((category << CATEGORY_SHIFT) | subrank)
    }

    /// The strongest five-card hand in this category, as a concrete [`Rank`].
    ///
    /// See [`minimum`](CoreRank::minimum). `CoreRank::StraightFlush.maximum()`
    /// is a royal flush and equals [`Rank::MAX`].
    #[must_use]
    pub const fn maximum(self) -> Rank {
        let (category, subrank) = match self {
            Self::HighCard => (1, 2370),
            Self::OnePair => (2, 3887),
            Self::TwoPair => (3, 936),
            Self::ThreeOfAKind => (4, 1027),
            Self::Straight => (5, 10),
            Self::Flush => (6, 1277),
            Self::FullHouse => (7, 156),
            Self::FourOfAKind => (8, 169),
            Self::StraightFlush => (9, 10),
        };
        Rank((category << CATEGORY_SHIFT) | subrank)
    }
}

impl std::fmt::Display for CoreRank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HighCard => write!(f, "High Card"),
            Self::OnePair => write!(f, "One Pair"),
            Self::TwoPair => write!(f, "Two Pair"),
            Self::ThreeOfAKind => write!(f, "Three of a Kind"),
            Self::Straight => write!(f, "Straight"),
            Self::Flush => write!(f, "Flush"),
            Self::FullHouse => write!(f, "Full House"),
            Self::FourOfAKind => write!(f, "Four of a Kind"),
            Self::StraightFlush => write!(f, "Straight Flush"),
        }
    }
}

/// Convert from `Rank` to `CoreRank` by stripping the sub-rank detail.
///
/// This is useful to reduce the cardinality of ranks, for example displaying
/// the possible outcomes of a hand without caring about exact tie-breakers.
impl From<Rank> for CoreRank {
    fn from(rank: Rank) -> Self {
        rank.category()
    }
}

/// Rank a hand, returning the best five-card [`Rank`] it makes.
///
/// This is the single entry point for ranking. It is implemented for the common
/// card containers ([`FlatHand`], [`Hand`], [`CardBitSet`], `Vec<Card>`,
/// `[Card]`, `&[Card]`), which fold their cards through the perfect-hash
/// evaluator.
///
/// It works for any card count the evaluator supports (up to seven); five-card
/// containers are simply the common case, ranked in a single lookup.
///
/// # Examples
/// ```
/// use rust_poker_engine::core::{CoreRank, FlatHand, Rankable};
///
/// // Best five of seven: two pair (eights and twos) with a king kicker.
/// let hand = FlatHand::new_from_str("2h2d8d8sKd6sTh").unwrap();
/// assert_eq!(hand.rank().category(), CoreRank::TwoPair);
///
/// // A five-card flush.
/// let flush = FlatHand::new_from_str("Ad8d9dTd5d").unwrap();
/// assert_eq!(flush.rank().category(), CoreRank::Flush);
/// ```
pub trait Rankable {
    fn rank(&self) -> Rank;
}

/// Incremental "best 5 of N" hand ranker for hot loops over hands that share
/// cards.
///
/// # Why use it
///
/// Ranking a 7-card hand all at once (e.g. [`Rankable::rank`]) re-folds every
/// card on every call. When you rank many hands that share a common prefix,
/// such as board enumeration or equity rollouts, that repeated folding
/// dominates. `SevenCardAccum` lets you tally the shared cards **once** and
/// extend cheaply.
///
/// # How to use it
///
/// Create one, [`add`](Self::add) each card, then call [`rank`](Self::rank) for
/// the best 5-card [`Rank`]. The result equals ranking all the added cards
/// together. Add at least five cards before calling `rank`.
///
/// ```
/// use rust_poker_engine::core::{Card, CoreRank, SevenCardAccum, Suit, Value};
///
/// let mut acc = SevenCardAccum::new();
/// for c in [
///     Card::new(Value::Ace, Suit::Spade),
///     Card::new(Value::King, Suit::Spade),
///     Card::new(Value::Queen, Suit::Spade),
///     Card::new(Value::Jack, Suit::Spade),
///     Card::new(Value::Ten, Suit::Spade),
/// ] {
///     acc.add(c);
/// }
/// // A royal flush, the strongest straight flush.
/// assert_eq!(acc.rank().category(), CoreRank::StraightFlush);
/// ```
///
/// # Reusing it for performance
///
/// The struct is [`Copy`] and only 16 bytes, so a partial tally is cheap to
/// clone. Tally the constant cards (hole + already-dealt board) once, then for
/// each candidate runout **copy** the accumulator and `add` only the remaining
/// one or two cards before `rank`, avoiding re-folding all seven cards from
/// scratch on every runout.
///
/// ```
/// use rust_poker_engine::core::{Card, SevenCardAccum, Suit, Value};
///
/// // Hole + flop: tally once.
/// let mut base = SevenCardAccum::new();
/// for c in [
///     Card::new(Value::Ace, Suit::Spade),
///     Card::new(Value::Ace, Suit::Heart),
///     Card::new(Value::King, Suit::Spade),
///     Card::new(Value::Seven, Suit::Club),
///     Card::new(Value::Two, Suit::Diamond),
/// ] {
///     base.add(c);
/// }
///
/// // Enumerate two turn+river runouts by copying the shared tally.
/// let mut runout_a = base; // Copy
/// runout_a.add(Card::new(Value::Ace, Suit::Club));
/// runout_a.add(Card::new(Value::Ace, Suit::Diamond)); // quad aces
///
/// let mut runout_b = base; // Copy again; `base` is untouched
/// runout_b.add(Card::new(Value::Queen, Suit::Heart));
/// runout_b.add(Card::new(Value::Jack, Suit::Diamond)); // pair of aces
///
/// assert!(runout_a.rank() > runout_b.rank());
/// ```
///
/// # Internals
///
/// A `SevenCardAccum` is exactly the `(key, mask)` pair the evaluator consumes:
/// `key` accumulates each card's rank multiplier and suit-count nibble, `mask`
/// records which cards are present. [`add`](Self::add) folds one card into both
/// with no branching, and [`rank`](Self::rank) hands them to the perfect-hash
/// evaluator in `crate::core::eval`. The representation and the tables are
/// documented in full in the `build.rs` header.
#[derive(Clone, Copy)]
pub struct SevenCardAccum {
    key: u64,
    mask: u64,
}

impl Default for SevenCardAccum {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl SevenCardAccum {
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self {
            key: eval::DEFAULT_KEY,
            mask: 0,
        }
    }

    /// Fold one card into the tally.
    #[inline]
    pub fn add(&mut self, c: Card) {
        eval::add_card(&mut self.key, &mut self.mask, u8::from(c));
    }

    /// Best 5-card [`Rank`] from the cards folded in so far.
    ///
    /// The perfect-hash tables only cover hands of up to seven cards (the most
    /// a Hold'em player ever holds: two hole cards plus a five-card board), so
    /// ranking more than seven distinct cards yields a meaningless score. A
    /// debug assertion guards against that misuse rather than silently
    /// returning garbage.
    #[inline]
    #[must_use]
    pub fn rank(&self) -> Rank {
        debug_assert!(
            self.mask.count_ones() <= 7,
            "hand evaluator supports at most 7 cards, got {}",
            self.mask.count_ones()
        );
        Rank::from_score(eval::evaluate_key(self.key, self.mask))
    }
}

impl std::ops::AddAssign<Card> for SevenCardAccum {
    #[inline]
    fn add_assign(&mut self, c: Card) {
        self.add(c);
    }
}

impl std::ops::Add<Card> for SevenCardAccum {
    type Output = SevenCardAccum;
    #[inline]
    fn add(mut self, c: Card) -> SevenCardAccum {
        SevenCardAccum::add(&mut self, c);
        self
    }
}

// Keep the documented size honest: a compile-time check so the rustdoc figure
// can't silently drift if a field is added.
const _: () = assert!(std::mem::size_of::<SevenCardAccum>() == 16);

/// Accumulate any card iterator and rank it.
fn rank_cards<I: Iterator<Item = Card>>(cards: I) -> Rank {
    let mut acc = SevenCardAccum::new();
    for c in cards {
        acc.add(c);
    }
    acc.rank()
}

impl Rankable for FlatHand {
    fn rank(&self) -> Rank {
        rank_cards(self.iter().copied())
    }
}

impl Rankable for Vec<Card> {
    fn rank(&self) -> Rank {
        rank_cards(self.iter().copied())
    }
}

impl Rankable for [Card] {
    fn rank(&self) -> Rank {
        rank_cards(self.iter().copied())
    }
}

impl Rankable for &[Card] {
    fn rank(&self) -> Rank {
        rank_cards(self.iter().copied())
    }
}

impl Rankable for Hand {
    fn rank(&self) -> Rank {
        rank_cards(self.iter())
    }
}

impl Rankable for CardBitSet {
    fn rank(&self) -> Rank {
        rank_cards((*self).into_iter())
    }
}
