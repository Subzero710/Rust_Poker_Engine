use thiserror::Error;

use super::Card;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RSPokerError {
    #[error("Unexpected value character")]
    UnexpectedValueChar,
    #[error("Unexpected suit character")]
    UnexpectedSuitChar,
    #[error("Too few characters to parse card")]
    TooFewChars,
    #[error("Holdem hands must have two cards")]
    HoldemHandSize,
    #[error("Duplicate card in hand: {0}")]
    DuplicateCardInHand(Card),
    #[error("Unparsed characters remaining")]
    UnparsedCharsRemaining,
    #[error("Offsuit modifier with matching suit")]
    OffSuitWithMatchingSuit,
    #[error("Suited modifier with no matching suit")]
    SuitedWithNoMatchingSuit,
    #[error("Invalid plus modifier")]
    InvalidPlusModifier,
    #[error("Invalid gap")]
    InvalidGap,
    #[error("Invalid suited pairs")]
    InvalidSuitedPairs,
    #[error("Invalid preflop notation: {0}")]
    InvalidPreflopNotation(String),
    #[error("Invalid strategy frequencies: {0}")]
    InvalidStrategyFrequencies(String),
    #[error("Invalid preflop hand size: {0}")]
    InvalidPreflopHandSize(usize),
}
