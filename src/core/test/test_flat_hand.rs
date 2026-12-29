use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::core::{Card, FlatHand, RSPokerError, Suit, Value};

fn hash_value<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn test_flat_hand_construction_mutation_and_indexing() {
    let empty = FlatHand::default();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);

    let as_card = Card::new(Value::Ace, Suit::Spade);
    let kh_card = Card::new(Value::King, Suit::Heart);
    let two_clubs = Card::new(Value::Two, Suit::Club);

    let mut hand = FlatHand::new_with_cards(vec![as_card, kh_card]);
    assert_eq!(hand.len(), 2);
    assert!(!hand.is_empty());
    assert_eq!(hand[0], as_card);
    assert_eq!(hand[1], kh_card);
    assert_eq!(&hand[..], &[as_card, kh_card]);
    assert_eq!(&hand[..1], &[as_card]);
    assert_eq!(&hand[1..], &[kh_card]);

    // push allows duplicates without verification
    hand.push(as_card);
    assert_eq!(hand.len(), 3);
    assert_eq!(hand[2], as_card);

    hand.extend([two_clubs]);
    assert_eq!(hand.len(), 4);

    let collected: Vec<Card> = hand.iter().copied().collect();
    assert_eq!(collected, vec![as_card, kh_card, as_card, two_clubs]);

    hand.truncate(2);
    assert_eq!(hand.len(), 2);
    assert_eq!(&hand[..], &[as_card, kh_card]);
}

#[test]
fn test_flat_hand_order_sensitive_equality_and_hash() {
    let as_card = Card::new(Value::Ace, Suit::Spade);
    let kh_card = Card::new(Value::King, Suit::Heart);

    let h1 = FlatHand::new_with_cards(vec![as_card, kh_card]);
    let h2 = FlatHand::new_with_cards(vec![as_card, kh_card]);
    let h_reversed = FlatHand::new_with_cards(vec![kh_card, as_card]);

    assert_eq!(h1, h2);
    assert_eq!(hash_value(&h1), hash_value(&h2));
    assert_ne!(h1, h_reversed);
}

#[test]
fn test_flat_hand_new_from_str() {
    let empty = FlatHand::new_from_str("").unwrap();
    assert!(empty.is_empty());

    // Sorted according to Card::Ord (value first, suit second)
    let parsed = FlatHand::new_from_str("As2cKh").unwrap();
    assert_eq!(
        &parsed[..],
        &[
            Card::new(Value::Two, Suit::Club),
            Card::new(Value::King, Suit::Heart),
            Card::new(Value::Ace, Suit::Spade),
        ]
    );

    assert_eq!(
        FlatHand::new_from_str("AsAs"),
        Err(RSPokerError::DuplicateCardInHand(Card::new(
            Value::Ace,
            Suit::Spade
        )))
    );
    assert_eq!(
        FlatHand::new_from_str("Xs"),
        Err(RSPokerError::UnexpectedValueChar)
    );
    assert_eq!(FlatHand::new_from_str("A"), Err(RSPokerError::TooFewChars));
}

#[cfg(feature = "serde")]
#[test]
fn test_flat_hand_serde() {
    let hand = FlatHand::new_from_str("AsKh").unwrap();
    let json = serde_json::to_string(&hand).unwrap();
    assert_eq!(json, "[\"Kh\",\"As\"]");
    let deserialized: FlatHand = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, hand);
}
