use std::collections::HashSet;

use super::super::{Card, RSPokerError, Suit, Value};

#[test]
fn test_suit_variants() {
    let suits = [Suit::Spade, Suit::Club, Suit::Heart, Suit::Diamond];
    assert_eq!(suits.len(), 4);
    assert_eq!(Suit::suits(), suits);
    assert_eq!(Suit::Spade, Suit::Spade);
    assert_ne!(Suit::Spade, Suit::Heart);
}

#[test]
fn test_value_variants() {
    let values = [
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
    assert_eq!(values.len(), 13);
    assert_eq!(Value::values(), values);
    assert_eq!(Value::Ace, Value::Ace);
    assert_ne!(Value::Two, Value::Ace);
}

#[test]
fn test_card_construction_and_equality() {
    let card1 = Card::new(Value::Ace, Suit::Spade);
    let card2 = Card::new(Value::Ace, Suit::Spade);
    let card3 = Card::new(Value::King, Suit::Heart);

    assert_eq!(card1, card2);
    assert_ne!(card1, card3);
    assert_eq!(card1.value, Value::Ace);
    assert_eq!(card1.suit, Suit::Spade);
}

#[test]
fn test_hashing_support() {
    let mut suit_set = HashSet::new();
    suit_set.insert(Suit::Spade);
    assert!(suit_set.contains(&Suit::Spade));

    let mut value_set = HashSet::new();
    value_set.insert(Value::Ace);
    assert!(value_set.contains(&Value::Ace));

    let mut card_set = HashSet::new();
    let card = Card::new(Value::Ace, Suit::Spade);
    card_set.insert(card);
    assert!(card_set.contains(&card));
}

#[test]
fn test_value_numeric_conversions() {
    for (idx, &val) in Value::values().iter().enumerate() {
        let raw = idx as u8;
        assert_eq!(Value::from_u8(raw), val);
        assert_eq!(Value::from(raw), val);
        assert_eq!(u8::from(val), raw);
    }
}

#[test]
#[should_panic]
fn test_value_from_u8_invalid_panics() {
    let _ = Value::from_u8(13u8);
}

#[test]
#[should_panic]
fn test_value_from_invalid_u8_panics() {
    let _ = Value::from(13u8);
}

#[test]
fn test_suit_numeric_conversions() {
    for (idx, &suit) in Suit::suits().iter().enumerate() {
        let raw = idx as u8;
        assert_eq!(Suit::from_u8(raw), suit);
        assert_eq!(Suit::from(raw), suit);
        assert_eq!(u8::from(suit), raw);
    }
}

#[test]
#[should_panic]
fn test_suit_from_u8_invalid_panics() {
    let _ = Suit::from_u8(4u8);
}

#[test]
#[should_panic]
fn test_suit_from_invalid_u8_panics() {
    let _ = Suit::from(4u8);
}

#[test]
fn test_card_numeric_conversions_and_ordering() {
    let num_values = Value::values().len() as u8;
    let mut seen_indices = HashSet::new();

    for (suit_idx, &suit) in Suit::suits().iter().enumerate() {
        for (val_idx, &value) in Value::values().iter().enumerate() {
            let expected_idx = (suit_idx as u8) * num_values + (val_idx as u8);
            let card = Card::new(value, suit);
            let actual_idx = u8::from(card);

            assert_eq!(actual_idx, expected_idx);
            assert_eq!(Card::from(actual_idx), card);
            assert!(seen_indices.insert(actual_idx));
        }
    }

    assert_eq!(seen_indices.len(), 52);

    assert!(Suit::Spade < Suit::Club);
    assert!(Suit::Club < Suit::Heart);
    assert!(Suit::Heart < Suit::Diamond);

    assert!(Value::Two < Value::Three);
    assert!(Value::King < Value::Ace);

    assert!(Card::new(Value::Two, Suit::Diamond) < Card::new(Value::Three, Suit::Spade));
    assert!(Card::new(Value::Ace, Suit::Spade) < Card::new(Value::Ace, Suit::Club));
    assert!(Card::new(Value::Ace, Suit::Club) < Card::new(Value::Ace, Suit::Heart));
    assert!(Card::new(Value::Ace, Suit::Heart) < Card::new(Value::Ace, Suit::Diamond));
}

#[test]
#[should_panic]
fn test_card_from_invalid_u8_panics() {
    let _ = Card::from(52u8);
}

#[test]
fn test_value_gap() {
    assert_eq!(Value::Ace.gap(Value::King), 1);
    assert_eq!(Value::King.gap(Value::Ace), 1);
    assert_eq!(Value::Two.gap(Value::Ace), 12);
    assert_eq!(Value::Ace.gap(Value::Two), 12);
    assert_eq!(Value::Queen.gap(Value::Queen), 0);
}

#[test]
fn test_value_char_conversions() {
    let mappings = [
        (Value::Two, '2'),
        (Value::Three, '3'),
        (Value::Four, '4'),
        (Value::Five, '5'),
        (Value::Six, '6'),
        (Value::Seven, '7'),
        (Value::Eight, '8'),
        (Value::Nine, '9'),
        (Value::Ten, 'T'),
        (Value::Jack, 'J'),
        (Value::Queen, 'Q'),
        (Value::King, 'K'),
        (Value::Ace, 'A'),
    ];

    for (val, ch) in mappings {
        assert_eq!(val.to_char(), ch);
        assert_eq!(char::from(val), ch);
        assert_eq!(Value::from_char(ch), Some(val));
        assert_eq!(Value::try_from(ch), Ok(val));
    }

    assert_eq!(Value::from_char('t'), Some(Value::Ten));
    assert_eq!(Value::try_from('t'), Ok(Value::Ten));
    assert_eq!(Value::try_from('j'), Ok(Value::Jack));
    assert_eq!(Value::try_from('q'), Ok(Value::Queen));
    assert_eq!(Value::try_from('k'), Ok(Value::King));
    assert_eq!(Value::try_from('a'), Ok(Value::Ace));

    assert_eq!(Value::from_char('1'), None);
    assert_eq!(Value::try_from('1'), Err(RSPokerError::UnexpectedValueChar));
    assert_eq!(Value::try_from('x'), Err(RSPokerError::UnexpectedValueChar));
    assert_eq!(Value::try_from('Z'), Err(RSPokerError::UnexpectedValueChar));
}

#[test]
fn test_suit_char_conversions() {
    let mappings = [
        (Suit::Spade, 's'),
        (Suit::Club, 'c'),
        (Suit::Heart, 'h'),
        (Suit::Diamond, 'd'),
    ];

    for (suit, ch) in mappings {
        assert_eq!(suit.to_char(), ch);
        assert_eq!(char::from(suit), ch);
        assert_eq!(Suit::from_char(ch), Some(suit));
        assert_eq!(Suit::try_from(ch), Ok(suit));
    }

    assert_eq!(Suit::from_char('S'), Some(Suit::Spade));
    assert_eq!(Suit::try_from('S'), Ok(Suit::Spade));
    assert_eq!(Suit::try_from('C'), Ok(Suit::Club));
    assert_eq!(Suit::try_from('H'), Ok(Suit::Heart));
    assert_eq!(Suit::try_from('D'), Ok(Suit::Diamond));

    assert_eq!(Suit::from_char('x'), None);
    assert_eq!(Suit::try_from('x'), Err(RSPokerError::UnexpectedSuitChar));
    assert_eq!(Suit::try_from('1'), Err(RSPokerError::UnexpectedSuitChar));
}

#[test]
fn test_card_parsing_length_errors() {
    assert_eq!(Card::try_from(""), Err(RSPokerError::TooFewChars));
    assert_eq!(Card::try_from("A"), Err(RSPokerError::TooFewChars));
    assert_eq!(
        Card::try_from("Asx"),
        Err(RSPokerError::UnparsedCharsRemaining)
    );
}

#[test]
fn test_card_parsing_value_and_suit_errors() {
    assert_eq!(Card::try_from("Xs"), Err(RSPokerError::UnexpectedValueChar));
    assert_eq!(Card::try_from("Ax"), Err(RSPokerError::UnexpectedSuitChar));
}

#[test]
fn test_card_formatting_and_roundtrip() {
    for val in Value::values() {
        for suit in Suit::suits() {
            let card = Card::new(val, suit);
            let formatted = card.to_string();
            assert_eq!(formatted.chars().count(), 2);
            assert_eq!(format!("{card:?}"), format!("Card({formatted})"));
            let parsed = Card::try_from(formatted.as_str()).unwrap();
            assert_eq!(card, parsed);
        }
    }

    assert_eq!(Card::new(Value::Ace, Suit::Spade).to_string(), "As");
    assert_eq!(Card::new(Value::King, Suit::Heart).to_string(), "Kh");
    assert_eq!(Card::new(Value::Ten, Suit::Club).to_string(), "Tc");
    assert_eq!(Card::new(Value::Two, Suit::Diamond).to_string(), "2d");

    assert_eq!(
        format!("{:?}", Card::new(Value::Ace, Suit::Spade)),
        "Card(As)"
    );
    assert_eq!(
        format!("{:?}", Card::new(Value::King, Suit::Heart)),
        "Card(Kh)"
    );
    assert_eq!(
        format!("{:?}", Card::new(Value::Two, Suit::Club)),
        "Card(2c)"
    );

    assert_eq!(Card::try_from("as"), Ok(Card::new(Value::Ace, Suit::Spade)));
    assert_eq!(
        Card::try_from("KH"),
        Ok(Card::new(Value::King, Suit::Heart))
    );
    assert_eq!(Card::try_from("tC"), Ok(Card::new(Value::Ten, Suit::Club)));
}

#[cfg(feature = "serde")]
#[test]
fn test_card_value_suit_serde() {
    for val in Value::values() {
        let val_json = serde_json::to_string(&val).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&val_json).unwrap(), val);
    }
    assert_eq!(serde_json::to_string(&Value::Ace).unwrap(), "\"Ace\"");

    for suit in Suit::suits() {
        let suit_json = serde_json::to_string(&suit).unwrap();
        assert_eq!(serde_json::from_str::<Suit>(&suit_json).unwrap(), suit);
    }
    assert_eq!(serde_json::to_string(&Suit::Heart).unwrap(), "\"Heart\"");

    for val in Value::values() {
        for suit in Suit::suits() {
            let card = Card::new(val, suit);
            let card_json = serde_json::to_string(&card).unwrap();
            assert_eq!(card_json, format!("\"{card}\""));
            assert_eq!(serde_json::from_str::<Card>(&card_json).unwrap(), card);
        }
    }

    assert!(serde_json::from_str::<Card>("\"Invalid\"").is_err());
    assert!(serde_json::from_str::<Card>("\"Xs\"").is_err());
    assert!(serde_json::from_str::<Card>("\"Ax\"").is_err());
}

#[cfg(feature = "arbitrary")]
#[test]
fn test_value_arbitrary() {
    use arbitrary::{Arbitrary, Unstructured};

    for byte in 0..=u8::MAX {
        let data = [byte];
        let mut unstructured = Unstructured::new(&data);
        let val = Value::arbitrary(&mut unstructured).unwrap();
        assert!(Value::values().contains(&val));
    }
}
