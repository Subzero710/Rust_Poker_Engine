use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::super::{Card, RSPokerError, Suit, Value};

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn test_error_display_and_traits() {
    let card = Card::new(Value::Ace, Suit::Spade);
    let cases = [
        (RSPokerError::UnexpectedValueChar, "Unable to parse value"),
        (RSPokerError::UnexpectedSuitChar, "Unable to parse suit"),
        (
            RSPokerError::TooFewChars,
            "Error parsing characters. Not enough chars",
        ),
        (
            RSPokerError::HoldemHandSize,
            "Holdem hands should never have more than 7 cards in them.",
        ),
        (
            RSPokerError::DuplicateCardInHand(card),
            "Card already added to hand As",
        ),
        (
            RSPokerError::UnparsedCharsRemaining,
            "Extra unparsed characters remaining",
        ),
        (RSPokerError::OffSuitWithMatchingSuit, "Hand is not suited"),
        (RSPokerError::SuitedWithNoMatchingSuit, "Hand is suited"),
        (RSPokerError::InvalidPlusModifier, "Invalid plus modifier"),
        (
            RSPokerError::InvalidGap,
            "The gap between cards must be at least one",
        ),
        (RSPokerError::InvalidSuitedPairs, "Pairs can't be suited."),
        (
            RSPokerError::InvalidPreflopNotation("AKz".to_string()),
            "Invalid preflop notation: AKz",
        ),
        (
            RSPokerError::InvalidStrategyFrequencies("bad".to_string()),
            "Invalid strategy frequencies: bad",
        ),
        (
            RSPokerError::InvalidPreflopHandSize(3),
            "Invalid preflop hand size: 3",
        ),
    ];

    let mut set = HashSet::new();
    for (err, expected_msg) in cases {
        assert_eq!(err.to_string(), expected_msg);
        let cloned = err.clone();
        assert_eq!(cloned, err);
        assert_eq!(hash_of(&cloned), hash_of(&err));
        assert!(set.insert(err.clone()));
        let std_err: &dyn std::error::Error = &err;
        assert!(std_err.source().is_none());
    }

    assert_eq!(set.len(), 14);
}
