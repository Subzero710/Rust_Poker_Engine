use thiserror::Error;

use super::Card;

#[derive(Error, Debug, Clone, PartialEq, Eq, Hash)]
pub enum RSPokerError {
    #[error("Unable to parse value")]
    UnexpectedValueChar,
    #[error("Unable to parse suit")]
    UnexpectedSuitChar,
    #[error("Error parsing characters. Not enough chars")]
    TooFewChars,
    #[error("Holdem hands should never have more than 7 cards in them.")]
    HoldemHandSize,
    #[error("Card already added to hand {0}")]
    DuplicateCardInHand(Card),
    #[error("Extra unparsed characters remaining")]
    UnparsedCharsRemaining,
    #[error("Hand is not suited")]
    OffSuitWithMatchingSuit,
    #[error("Hand is suited")]
    SuitedWithNoMatchingSuit,
    #[error("Invalid plus modifier")]
    InvalidPlusModifier,
    #[error("The gap between cards must be at least one")]
    InvalidGap,
    #[error("Pairs can't be suited.")]
    InvalidSuitedPairs,
    #[error("Invalid preflop notation: {0}")]
    InvalidPreflopNotation(String),
    #[error("Invalid strategy frequencies: {0}")]
    InvalidStrategyFrequencies(String),
    #[error("Invalid preflop hand size: {0}")]
    InvalidPreflopHandSize(usize),
}
