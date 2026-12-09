use super::super::{Card, RSPokerError, Suit, Value};

#[test]
fn test_error_display_and_traits() {
    let card = Card::new(Value::Ace, Suit::Spade);
    let cases = [
        (
            RSPokerError::UnexpectedValueChar,
            "Unexpected value character",
        ),
        (
            RSPokerError::UnexpectedSuitChar,
            "Unexpected suit character",
        ),
        (
            RSPokerError::TooFewChars,
            "Too few characters to parse card",
        ),
        (
            RSPokerError::HoldemHandSize,
            "Holdem hands must have two cards",
        ),
        (
            RSPokerError::DuplicateCardInHand(card),
            "Duplicate card in hand: As",
        ),
        (
            RSPokerError::UnparsedCharsRemaining,
            "Unparsed characters remaining",
        ),
        (
            RSPokerError::OffSuitWithMatchingSuit,
            "Offsuit modifier with matching suit",
        ),
        (
            RSPokerError::SuitedWithNoMatchingSuit,
            "Suited modifier with no matching suit",
        ),
        (RSPokerError::InvalidPlusModifier, "Invalid plus modifier"),
        (RSPokerError::InvalidGap, "Invalid gap"),
        (RSPokerError::InvalidSuitedPairs, "Invalid suited pairs"),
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

    for (err, expected_msg) in cases {
        assert_eq!(err.to_string(), expected_msg);
        assert_eq!(err.clone(), err);
        let std_err: &dyn std::error::Error = &err;
        assert!(std_err.source().is_none());
    }
}
