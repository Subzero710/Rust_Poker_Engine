use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::core::{Card, CardBitSet, Hand, RSPokerError, Suit, Value};

fn ace_of_spades() -> Card {
    Card::new(Value::Ace, Suit::Spade)
}

fn king_of_hearts() -> Card {
    Card::new(Value::King, Suit::Heart)
}

fn two_of_clubs() -> Card {
    Card::new(Value::Two, Suit::Club)
}

fn queen_of_diamonds() -> Card {
    Card::new(Value::Queen, Suit::Diamond)
}

fn hash_value<T: Hash>(item: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    item.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn test_new_produces_empty_hand() {
    let hand = Hand::new();
    assert_eq!(hand.count(), 0);
    assert!(hand.is_empty());
}

#[test]
fn test_default_produces_empty_hand() {
    let hand = Hand::default();
    assert_eq!(hand, Hand::new());
    assert_eq!(hand.count(), 0);
    assert!(hand.is_empty());
}

#[test]
fn test_new_with_empty_vec() {
    let hand = Hand::new_with_cards(Vec::new());
    assert_eq!(hand.count(), 0);
    assert!(hand.is_empty());
}

#[test]
fn test_new_with_multiple_distinct_cards() {
    let cards = vec![ace_of_spades(), king_of_hearts(), two_of_clubs()];
    let hand = Hand::new_with_cards(cards);

    assert_eq!(hand.count(), 3);
    assert!(!hand.is_empty());
    assert!(hand.contains(&ace_of_spades()));
    assert!(hand.contains(&king_of_hearts()));
    assert!(hand.contains(&two_of_clubs()));
    assert!(!hand.contains(&queen_of_diamonds()));
}

#[test]
fn test_new_with_duplicate_cards() {
    let cards = vec![ace_of_spades(), king_of_hearts(), ace_of_spades()];
    let hand = Hand::new_with_cards(cards);

    assert_eq!(hand.count(), 2);
    assert!(hand.contains(&ace_of_spades()));
    assert!(hand.contains(&king_of_hearts()));
}

#[test]
fn test_membership_checks() {
    let mut hand = Hand::new();
    let card = ace_of_spades();

    assert!(!hand.contains(&card));
    hand.insert(card);
    assert!(hand.contains(&card));
}

#[test]
fn test_insert_absent_card() {
    let mut hand = Hand::new();
    let card = ace_of_spades();

    assert!(hand.insert(card));
    assert_eq!(hand.count(), 1);
    assert!(hand.contains(&card));
}

#[test]
fn test_insert_existing_card() {
    let mut hand = Hand::new();
    let card = ace_of_spades();

    assert!(hand.insert(card));
    assert!(!hand.insert(card));
    assert_eq!(hand.count(), 1);
}

#[test]
fn test_remove_present_card() {
    let mut hand = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts()]);

    assert!(hand.remove(&ace_of_spades()));
    assert!(!hand.contains(&ace_of_spades()));
    assert!(hand.contains(&king_of_hearts()));
    assert_eq!(hand.count(), 1);
}

#[test]
fn test_remove_absent_card() {
    let mut hand = Hand::new_with_cards(vec![ace_of_spades()]);

    assert!(!hand.remove(&king_of_hearts()));
    assert_eq!(hand.count(), 1);
    assert!(hand.contains(&ace_of_spades()));
}

#[test]
fn test_count_and_is_empty_transitions() {
    let mut hand = Hand::new();
    assert!(hand.is_empty());
    assert_eq!(hand.count(), 0);

    hand.insert(ace_of_spades());
    assert!(!hand.is_empty());
    assert_eq!(hand.count(), 1);

    hand.insert(king_of_hearts());
    assert!(!hand.is_empty());
    assert_eq!(hand.count(), 2);

    hand.insert(ace_of_spades());
    assert_eq!(hand.count(), 2);

    hand.remove(&ace_of_spades());
    assert!(!hand.is_empty());
    assert_eq!(hand.count(), 1);

    hand.remove(&king_of_hearts());
    assert!(hand.is_empty());
    assert_eq!(hand.count(), 0);
}

#[test]
fn test_clear_empty_hand() {
    let mut hand = Hand::new();
    hand.clear();

    assert_eq!(hand.count(), 0);
    assert!(hand.is_empty());
}

#[test]
fn test_clear_non_empty_hand() {
    let mut hand = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts(), two_of_clubs()]);
    hand.clear();

    assert_eq!(hand.count(), 0);
    assert!(hand.is_empty());
    assert!(!hand.contains(&ace_of_spades()));
    assert!(!hand.contains(&king_of_hearts()));
    assert!(!hand.contains(&two_of_clubs()));
}

#[test]
fn test_iter_empty_hand() {
    let hand = Hand::new();
    let collected: Vec<Card> = hand.iter().collect();
    assert!(collected.is_empty());
}

#[test]
fn test_iter_non_empty_hand_returns_each_card_once() {
    let expected = [ace_of_spades(), king_of_hearts(), two_of_clubs()];
    let hand = Hand::new_with_cards(expected.to_vec());

    let collected: Vec<Card> = hand.iter().collect();
    assert_eq!(collected.len(), expected.len());

    let unique: HashSet<Card> = collected.into_iter().collect();
    assert_eq!(unique.len(), expected.len());
    for card in expected {
        assert!(unique.contains(&card));
    }
}

#[test]
fn test_iter_excludes_removed_cards() {
    let mut hand = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts(), two_of_clubs()]);
    assert!(hand.remove(&king_of_hearts()));

    let collected: HashSet<Card> = hand.iter().collect();
    assert_eq!(collected.len(), 2);
    assert!(collected.contains(&ace_of_spades()));
    assert!(collected.contains(&two_of_clubs()));
    assert!(!collected.contains(&king_of_hearts()));
}

#[test]
fn test_extend_with_distinct_cards() {
    let mut hand = Hand::new_with_cards(vec![ace_of_spades()]);
    hand.extend([king_of_hearts(), two_of_clubs()]);

    assert_eq!(hand.count(), 3);
    assert!(hand.contains(&ace_of_spades()));
    assert!(hand.contains(&king_of_hearts()));
    assert!(hand.contains(&two_of_clubs()));
}

#[test]
fn test_extend_with_duplicate_cards() {
    let mut hand = Hand::new_with_cards(vec![ace_of_spades()]);
    hand.extend([ace_of_spades(), king_of_hearts(), king_of_hearts()]);

    assert_eq!(hand.count(), 2);
    assert!(hand.contains(&ace_of_spades()));
    assert!(hand.contains(&king_of_hearts()));
}

#[test]
fn test_into_card_bit_set() {
    let hand = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts()]);
    let bitset: CardBitSet = hand.into();

    assert_eq!(bitset.count(), 2);
    assert!(bitset.contains(ace_of_spades()));
    assert!(bitset.contains(king_of_hearts()));
    assert!(!bitset.contains(two_of_clubs()));
}

#[test]
fn test_intersection_disjoint_hands() {
    let hand_a = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts()]);
    let hand_b = Hand::new_with_cards(vec![two_of_clubs(), queen_of_diamonds()]);

    let intersection = hand_a & hand_b;
    assert!(intersection.is_empty());
    assert_eq!(intersection.count(), 0);
}

#[test]
fn test_intersection_partially_overlapping_hands() {
    let hand_a = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts(), two_of_clubs()]);
    let hand_b = Hand::new_with_cards(vec![king_of_hearts(), two_of_clubs(), queen_of_diamonds()]);

    let intersection = hand_a & hand_b;
    let expected = Hand::new_with_cards(vec![king_of_hearts(), two_of_clubs()]);
    assert_eq!(intersection, expected);
    assert_eq!(intersection.count(), 2);
}

#[test]
fn test_intersection_identical_hands() {
    let hand_a = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts()]);
    let hand_b = Hand::new_with_cards(vec![king_of_hearts(), ace_of_spades()]);

    let intersection = hand_a & hand_b;
    assert_eq!(intersection, hand_a);
    assert_eq!(intersection.count(), 2);
}

#[test]
fn test_bitand_assign() {
    let mut hand_a = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts(), two_of_clubs()]);
    let hand_b = Hand::new_with_cards(vec![king_of_hearts(), two_of_clubs(), queen_of_diamonds()]);

    hand_a &= hand_b;
    assert_eq!(
        hand_a,
        Hand::new_with_cards(vec![king_of_hearts(), two_of_clubs()])
    );
}

#[test]
fn test_equality_and_hash_independent_of_insertion_order() {
    let mut hand1 = Hand::new();
    hand1.insert(ace_of_spades());
    hand1.insert(king_of_hearts());
    hand1.insert(two_of_clubs());

    let mut hand2 = Hand::new();
    hand2.insert(two_of_clubs());
    hand2.insert(ace_of_spades());
    hand2.insert(king_of_hearts());

    assert_eq!(hand1, hand2);
    assert_eq!(hash_value(&hand1), hash_value(&hand2));
}

#[test]
fn test_can_hold_all_cards_from_default_bitset() {
    let all_cards: Vec<Card> = CardBitSet::default().into_iter().collect();
    let expected_count = all_cards.len();

    let mut hand_from_insert = Hand::new();
    for &card in &all_cards {
        assert!(hand_from_insert.insert(card));
    }

    assert_eq!(hand_from_insert.count(), expected_count);
    assert!(!hand_from_insert.is_empty());
    for &card in &all_cards {
        assert!(hand_from_insert.contains(&card));
    }

    let hand_from_vec = Hand::new_with_cards(all_cards);
    assert_eq!(hand_from_vec.count(), expected_count);
    assert_eq!(hand_from_vec, hand_from_insert);
}

#[test]
fn test_inequality_for_different_cards_with_same_count() {
    let hand1 = Hand::new_with_cards(vec![ace_of_spades(), king_of_hearts()]);
    let hand2 = Hand::new_with_cards(vec![ace_of_spades(), two_of_clubs()]);
    let hand3 = Hand::new_with_cards(vec![two_of_clubs(), queen_of_diamonds()]);

    assert_eq!(hand1.count(), hand2.count());
    assert_eq!(hand1.count(), hand3.count());
    assert_ne!(hand1, hand2);
    assert_ne!(hand1, hand3);
}

#[test]
fn test_hand_new_from_str() {
    let empty = Hand::new_from_str("").unwrap();
    assert!(empty.is_empty());

    let hand = Hand::new_from_str("AsKh2c").unwrap();
    assert_eq!(hand.count(), 3);
    assert!(hand.contains(&ace_of_spades()));
    assert!(hand.contains(&king_of_hearts()));
    assert!(hand.contains(&two_of_clubs()));

    let case_insensitive = Hand::new_from_str("askH2C").unwrap();
    assert_eq!(hand, case_insensitive);

    // Supports arbitrary valid hand sizes without Hold'em restriction
    let seven = Hand::new_from_str("AsKsQsJsTs9s8s").unwrap();
    assert_eq!(seven.count(), 7);

    // Invalid inputs
    assert_eq!(
        Hand::new_from_str("Xs"),
        Err(RSPokerError::UnexpectedValueChar)
    );
    assert_eq!(
        Hand::new_from_str("Ax"),
        Err(RSPokerError::UnexpectedSuitChar)
    );
    assert_eq!(Hand::new_from_str("A"), Err(RSPokerError::TooFewChars));
    assert_eq!(Hand::new_from_str("AsK"), Err(RSPokerError::TooFewChars));
    assert_eq!(
        Hand::new_from_str("AsAs"),
        Err(RSPokerError::DuplicateCardInHand(ace_of_spades()))
    );
}

#[cfg(feature = "serde")]
#[test]
fn test_hand_serde() {
    let hand = Hand::new_from_str("AsKh").unwrap();
    let json = serde_json::to_string(&hand).unwrap();
    let deserialized: Hand = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, hand);
}
