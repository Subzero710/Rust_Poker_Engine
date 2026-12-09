use std::fmt;

use super::error::RSPokerError;

const SUITS: [Suit; 4] = [Suit::Spade, Suit::Club, Suit::Heart, Suit::Diamond];

const VALUES: [Value; 13] = [
    Value::Two,
    Value::Three,
    Value::Four,
    Value::Five,
    Value::Six,
    Value::Seven,
    Value::Eight,
    Value::Nine,
    Value::Ten,
    Value::Jack,
    Value::Queen,
    Value::King,
    Value::Ace,
];

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Suit {
    Spade = 0,
    Club = 1,
    Heart = 2,
    Diamond = 3,
}

impl Suit {
    #[must_use]
    pub const fn suits() -> [Self; 4] {
        SUITS
    }

    #[must_use]
    pub const fn from_u8(s: u8) -> Option<Self> {
        match s {
            0 => Some(Self::Spade),
            1 => Some(Self::Club),
            2 => Some(Self::Heart),
            3 => Some(Self::Diamond),
            _ => None,
        }
    }

    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            's' | 'S' => Some(Self::Spade),
            'c' | 'C' => Some(Self::Club),
            'h' | 'H' => Some(Self::Heart),
            'd' | 'D' => Some(Self::Diamond),
            _ => None,
        }
    }

    #[must_use]
    pub const fn to_char(self) -> char {
        match self {
            Self::Spade => 's',
            Self::Club => 'c',
            Self::Heart => 'h',
            Self::Diamond => 'd',
        }
    }
}

impl From<u8> for Suit {
    fn from(s: u8) -> Self {
        Self::from_u8(s).expect("Invalid suit value")
    }
}

impl From<Suit> for u8 {
    fn from(suit: Suit) -> Self {
        suit as u8
    }
}

impl TryFrom<char> for Suit {
    type Error = RSPokerError;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        Self::from_char(c).ok_or(RSPokerError::UnexpectedSuitChar)
    }
}

impl From<Suit> for char {
    fn from(suit: Suit) -> Self {
        suit.to_char()
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "arbitrary", derive(arbitrary::Arbitrary))]
pub enum Value {
    Two = 0,
    Three = 1,
    Four = 2,
    Five = 3,
    Six = 4,
    Seven = 5,
    Eight = 6,
    Nine = 7,
    Ten = 8,
    Jack = 9,
    Queen = 10,
    King = 11,
    Ace = 12,
}

impl Value {
    #[must_use]
    pub const fn values() -> [Self; 13] {
        VALUES
    }

    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Two),
            1 => Some(Self::Three),
            2 => Some(Self::Four),
            3 => Some(Self::Five),
            4 => Some(Self::Six),
            5 => Some(Self::Seven),
            6 => Some(Self::Eight),
            7 => Some(Self::Nine),
            8 => Some(Self::Ten),
            9 => Some(Self::Jack),
            10 => Some(Self::Queen),
            11 => Some(Self::King),
            12 => Some(Self::Ace),
            _ => None,
        }
    }

    #[must_use]
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            '2' => Some(Self::Two),
            '3' => Some(Self::Three),
            '4' => Some(Self::Four),
            '5' => Some(Self::Five),
            '6' => Some(Self::Six),
            '7' => Some(Self::Seven),
            '8' => Some(Self::Eight),
            '9' => Some(Self::Nine),
            'T' | 't' => Some(Self::Ten),
            'J' | 'j' => Some(Self::Jack),
            'Q' | 'q' => Some(Self::Queen),
            'K' | 'k' => Some(Self::King),
            'A' | 'a' => Some(Self::Ace),
            _ => None,
        }
    }

    #[must_use]
    pub const fn to_char(self) -> char {
        match self {
            Self::Two => '2',
            Self::Three => '3',
            Self::Four => '4',
            Self::Five => '5',
            Self::Six => '6',
            Self::Seven => '7',
            Self::Eight => '8',
            Self::Nine => '9',
            Self::Ten => 'T',
            Self::Jack => 'J',
            Self::Queen => 'Q',
            Self::King => 'K',
            Self::Ace => 'A',
        }
    }

    #[must_use]
    pub const fn gap(self, other: Self) -> u8 {
        (self as u8).abs_diff(other as u8)
    }
}

impl From<u8> for Value {
    fn from(v: u8) -> Self {
        Self::from_u8(v).expect("Invalid card value")
    }
}

impl From<Value> for u8 {
    fn from(value: Value) -> Self {
        value as u8
    }
}

impl TryFrom<char> for Value {
    type Error = RSPokerError;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        Self::from_char(c).ok_or(RSPokerError::UnexpectedValueChar)
    }
}

impl From<Value> for char {
    fn from(value: Value) -> Self {
        value.to_char()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Card {
    pub value: Value,
    pub suit: Suit,
}

impl Card {
    #[must_use]
    pub const fn new(value: Value, suit: Suit) -> Self {
        Self { value, suit }
    }
}

impl From<Card> for u8 {
    fn from(card: Card) -> Self {
        let num_values = Value::values().len() as u8;
        u8::from(card.suit) * num_values + u8::from(card.value)
    }
}

impl From<u8> for Card {
    fn from(index: u8) -> Self {
        let num_values = Value::values().len() as u8;
        let num_suits = Suit::suits().len() as u8;
        assert!(index < num_values * num_suits, "Invalid card index");

        let suit = Suit::from(index / num_values);
        let value = Value::from(index % num_values);
        Self::new(value, suit)
    }
}

impl TryFrom<&str> for Card {
    type Error = RSPokerError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let mut chars = s.chars();
        let v_char = chars.next().ok_or(RSPokerError::TooFewChars)?;
        let s_char = chars.next().ok_or(RSPokerError::TooFewChars)?;

        let value = Value::try_from(v_char)?;
        let suit = Suit::try_from(s_char)?;

        if chars.next().is_some() {
            return Err(RSPokerError::UnparsedCharsRemaining);
        }

        Ok(Self::new(value, suit))
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.value.to_char(), self.suit.to_char())
    }
}

impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Card({self})")
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Card {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Card {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::try_from(s.as_str()).map_err(serde::de::Error::custom)
    }
}
