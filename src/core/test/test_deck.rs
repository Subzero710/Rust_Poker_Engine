use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::core::{Card, CardBitSet, Deck};

#[test]
fn test_new_empty() {
    let deck = Deck::new();
    assert_eq!(deck.len(), 0);
    assert_eq!(deck.count(), 0);
    assert!(deck.is_empty());
}

#[test]
fn test_default_contains_52_cards() {
    let deck = Deck::default();
    assert_eq!(deck.len(), 52);
    assert_eq!(deck.count(), 52);
    assert!(!deck.is_empty());
}

#[test]
fn test_default_contains_every_possible_card() {
    let deck = Deck::default();
    for card in CardBitSet::default() {
        assert!(deck.contains(&card));
    }
}

#[test]
fn test_membership_checks() {
    let mut deck = Deck::new();
    let card = CardBitSet::default().into_iter().next().unwrap();
    assert!(!deck.contains(&card));
    deck.insert(card);
    assert!(deck.contains(&card));
}

#[test]
fn test_insert_absent_card() {
    let mut deck = Deck::new();
    let card = CardBitSet::default().into_iter().next().unwrap();
    assert!(deck.insert(card));
    assert!(deck.contains(&card));
    assert_eq!(deck.len(), 1);
    assert_eq!(deck.count(), 1);
}

#[test]
fn test_insert_already_present_card() {
    let mut deck = Deck::new();
    let card = CardBitSet::default().into_iter().next().unwrap();
    assert!(deck.insert(card));
    assert!(!deck.insert(card));
    assert_eq!(deck.len(), 1);
}

#[test]
fn test_remove_present_card() {
    let mut deck = Deck::default();
    let card = CardBitSet::default().into_iter().next().unwrap();
    assert!(deck.contains(&card));
    assert!(deck.remove(&card));
    assert!(!deck.contains(&card));
}

#[test]
fn test_remove_absent_card() {
    let mut deck = Deck::new();
    let card = CardBitSet::default().into_iter().next().unwrap();
    assert!(!deck.remove(&card));
    assert_eq!(deck.len(), 0);
}

#[test]
fn test_length_changes_after_insertion_and_removal() {
    let mut deck = Deck::new();
    let mut iter = CardBitSet::default().into_iter();
    let card1 = iter.next().unwrap();
    let card2 = iter.next().unwrap();

    assert_eq!(deck.len(), 0);

    deck.insert(card1);
    assert_eq!(deck.len(), 1);

    deck.insert(card2);
    assert_eq!(deck.len(), 2);

    deck.insert(card1);
    assert_eq!(deck.len(), 2);

    deck.remove(&card1);
    assert_eq!(deck.len(), 1);

    deck.remove(&card1);
    assert_eq!(deck.len(), 1);

    deck.remove(&card2);
    assert_eq!(deck.len(), 0);
}

#[test]
fn test_is_empty_consistency() {
    let mut deck = Deck::new();
    assert!(deck.is_empty());
    assert_eq!(deck.len(), 0);

    let card = CardBitSet::default().into_iter().next().unwrap();
    deck.insert(card);
    assert!(!deck.is_empty());
    assert_ne!(deck.len(), 0);

    deck.remove(&card);
    assert!(deck.is_empty());
    assert_eq!(deck.len(), 0);
}

#[test]
fn test_iter_empty_deck() {
    let deck = Deck::new();
    let cards: Vec<Card> = deck.iter().collect();
    assert!(cards.is_empty());
}

#[test]
fn test_iter_non_empty_deck_and_removed_cards() {
    let mut deck = Deck::default();
    let removed_card = CardBitSet::default().into_iter().next().unwrap();
    deck.remove(&removed_card);

    let collected: Vec<Card> = deck.iter().collect();
    assert_eq!(collected.len(), 51);
    assert!(!collected.contains(&removed_card));

    let mut unique_check = Deck::new();
    for card in collected {
        assert!(unique_check.insert(card));
    }
    assert_eq!(unique_check.len(), 51);
}

#[test]
fn test_consuming_iteration() {
    let mut deck = Deck::new();
    let mut iter = CardBitSet::default().into_iter();
    let card1 = iter.next().unwrap();
    let card2 = iter.next().unwrap();

    deck.insert(card1);
    deck.insert(card2);

    let mut count = 0;
    let mut found1 = false;
    let mut found2 = false;

    for card in deck {
        count += 1;
        if card == card1 {
            found1 = true;
        }
        if card == card2 {
            found2 = true;
        }
    }

    assert_eq!(count, 2);
    assert!(found1);
    assert!(found2);
}

#[test]
fn test_from_empty_card_bit_set() {
    let empty_bitset = CardBitSet::new();
    let deck: Deck = empty_bitset.into();
    assert!(deck.is_empty());
    assert_eq!(deck.len(), 0);
}

#[test]
fn test_from_non_empty_card_bit_set() {
    let mut bitset = CardBitSet::new();
    let mut iter = CardBitSet::default().into_iter();
    let card1 = iter.next().unwrap();
    let card2 = iter.next().unwrap();

    bitset.insert(card1);
    bitset.insert(card2);

    let deck: Deck = bitset.into();
    assert_eq!(deck.len(), 2);
    assert!(deck.contains(&card1));
    assert!(deck.contains(&card2));
}

#[test]
fn test_deck_equality() {
    let mut deck1 = Deck::new();
    let mut deck2 = Deck::new();

    let mut iter = CardBitSet::default().into_iter();
    let card1 = iter.next().unwrap();
    let card2 = iter.next().unwrap();

    deck1.insert(card1);
    deck1.insert(card2);

    deck2.insert(card2);
    deck2.insert(card1);

    assert_eq!(deck1, deck2);

    deck2.remove(&card1);
    assert_ne!(deck1, deck2);
}

#[test]
fn test_random_deal_until_exhaustion() {
    let mut rng = StdRng::seed_from_u64(12345);
    let mut deck = Deck::default();
    let mut dealt = HashSet::new();

    for expected_remaining in (0..52).rev() {
        let card = deck.deal(&mut rng).expect("deck should still have cards");
        assert!(dealt.insert(card), "duplicate card dealt: {card}");
        assert_eq!(deck.count(), expected_remaining);
        assert_eq!(deck.len(), expected_remaining);
        assert!(!deck.contains(&card));
    }

    assert!(deck.is_empty());
    assert_eq!(deck.deal(&mut rng), None);
}

#[cfg(feature = "serde")]
#[test]
fn test_deck_serde() {
    let deck = Deck::default();
    let json = serde_json::to_string(&deck).unwrap();
    let deserialized: Deck = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, deck);
}
