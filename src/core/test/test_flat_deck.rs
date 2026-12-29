use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::core::{Card, CardBitSet, Deck, FlatDeck};

fn sample_cards(n: usize) -> Vec<Card> {
    CardBitSet::default().into_iter().take(n).collect()
}

#[test]
fn test_from_empty_vec() {
    let deck = FlatDeck::from(Vec::new());
    assert!(deck.is_empty());
    assert_eq!(deck.len(), 0);
}

#[test]
fn test_from_non_empty_vec_preserves_order_and_duplicates() {
    let cards = sample_cards(2);
    let input = vec![cards[0], cards[1], cards[0]];
    let deck = FlatDeck::from(input);

    assert_eq!(deck.len(), 3);
    assert!(!deck.is_empty());
    assert_eq!(deck[0], cards[0]);
    assert_eq!(deck[1], cards[1]);
    assert_eq!(deck[2], cards[0]);
}

#[test]
fn test_len_and_is_empty() {
    let mut deck = FlatDeck::from(Vec::new());
    assert!(deck.is_empty());
    assert_eq!(deck.len(), 0);

    let cards = sample_cards(2);
    deck.push(cards[0]);
    assert!(!deck.is_empty());
    assert_eq!(deck.len(), 1);

    deck.push(cards[1]);
    assert!(!deck.is_empty());
    assert_eq!(deck.len(), 2);

    deck.deal();
    assert!(!deck.is_empty());
    assert_eq!(deck.len(), 1);

    deck.deal();
    assert!(deck.is_empty());
    assert_eq!(deck.len(), 0);
}

#[test]
fn test_push_single_multiple_and_duplicates() {
    let cards = sample_cards(2);
    let mut deck = FlatDeck::from(Vec::new());

    deck.push(cards[0]);
    assert_eq!(deck.len(), 1);
    assert_eq!(deck[0], cards[0]);

    deck.push(cards[1]);
    assert_eq!(deck.len(), 2);
    assert_eq!(deck[0], cards[0]);
    assert_eq!(deck[1], cards[1]);

    deck.push(cards[0]);
    assert_eq!(deck.len(), 3);
    assert_eq!(deck[0], cards[0]);
    assert_eq!(deck[1], cards[1]);
    assert_eq!(deck[2], cards[0]);
}

#[test]
fn test_deal_empty_single_and_lifo_order() {
    let mut empty = FlatDeck::from(Vec::new());
    assert_eq!(empty.deal(), None);
    assert_eq!(empty.len(), 0);

    let cards = sample_cards(3);
    let mut single = FlatDeck::from(vec![cards[0]]);
    assert_eq!(single.deal(), Some(cards[0]));
    assert_eq!(single.deal(), None);
    assert!(single.is_empty());

    let mut deck = FlatDeck::from(cards.clone());
    assert_eq!(deck.len(), 3);
    assert_eq!(deck.deal(), Some(cards[2]));
    assert_eq!(deck.len(), 2);
    assert_eq!(deck.deal(), Some(cards[1]));
    assert_eq!(deck.len(), 1);
    assert_eq!(deck.deal(), Some(cards[0]));
    assert_eq!(deck.len(), 0);
    assert_eq!(deck.deal(), None);
}

#[test]
fn test_indexing() {
    let cards = sample_cards(4);
    let deck = FlatDeck::from(cards.clone());

    assert_eq!(deck[0], cards[0]);
    assert_eq!(deck[3], cards[3]);
    assert_eq!(&deck[1..3], &cards[1..3]);
    assert_eq!(&deck[..2], &cards[..2]);
    assert_eq!(&deck[2..], &cards[2..]);
    assert_eq!(&deck[..], &cards[..]);
    assert_eq!(deck.len(), 4);
}

#[test]
#[should_panic]
fn test_index_usize_out_of_bounds() {
    let cards = sample_cards(3);
    let deck = FlatDeck::from(cards);
    let _ = deck[3];
}

#[test]
#[should_panic]
fn test_index_range_out_of_bounds() {
    let cards = sample_cards(3);
    let deck = FlatDeck::from(cards);
    let _ = &deck[1..4];
}

#[test]
#[should_panic]
fn test_index_range_inverted() {
    let cards = sample_cards(3);
    let deck = FlatDeck::from(cards);
    let start = 2;
    let end = 1;
    let _ = &deck[start..end];
}

#[test]
#[should_panic]
fn test_index_range_to_out_of_bounds() {
    let cards = sample_cards(3);
    let deck = FlatDeck::from(cards);
    let _ = &deck[..4];
}

#[test]
#[should_panic]
fn test_index_range_from_out_of_bounds() {
    let cards = sample_cards(3);
    let deck = FlatDeck::from(cards);
    let _ = &deck[4..];
}

#[test]
fn test_order_sensitive_equality() {
    let cards = sample_cards(2);
    let deck_a = FlatDeck::from(vec![cards[0], cards[1]]);
    let deck_b = FlatDeck::from(vec![cards[0], cards[1]]);
    let deck_reversed = FlatDeck::from(vec![cards[1], cards[0]]);

    assert_eq!(deck_a, deck_b);
    assert_ne!(deck_a, deck_reversed);
}

#[test]
fn test_from_empty_deck() {
    let source = Deck::new();
    let flat = FlatDeck::from(source);
    assert!(flat.is_empty());
    assert_eq!(flat.len(), 0);
}

#[test]
fn test_from_non_empty_deck_is_sorted_and_preserves_cards() {
    let cards = sample_cards(5);
    let mut source1 = Deck::new();
    let mut source2 = Deck::new();
    for &card in &cards {
        source1.insert(card);
    }
    for &card in cards.iter().rev() {
        source2.insert(card);
    }

    let flat1 = FlatDeck::from(source1);
    let flat2 = FlatDeck::from(source2);
    assert_eq!(flat1, flat2);
    assert_eq!(flat1.len(), cards.len());
    assert!(flat1[..].windows(2).all(|w| w[0] < w[1]));

    let mut flat = flat1;
    let expected: HashSet<Card> = cards.into_iter().collect();
    let mut actual = HashSet::new();
    while let Some(card) = flat.deal() {
        assert!(actual.insert(card));
    }

    assert_eq!(actual, expected);
}

#[test]
fn test_from_full_standard_deck() {
    let source = Deck::default();
    let mut flat = FlatDeck::from(source);
    assert_eq!(flat.len(), 52);
    assert!(flat[..].windows(2).all(|w| w[0] < w[1]));

    let mut actual = HashSet::new();
    while let Some(card) = flat.deal() {
        assert!(actual.insert(card));
    }

    let expected: HashSet<Card> = CardBitSet::default().into_iter().collect();
    assert_eq!(actual, expected);
}

#[test]
fn test_default_flat_deck_contains_all_52_unique_cards() {
    let deck = FlatDeck::default();
    assert_eq!(deck.len(), 52);

    let unique: HashSet<Card> = deck[..].iter().copied().collect();
    assert_eq!(unique.len(), 52);
}

#[test]
fn test_shuffle_determinism_and_preservation() {
    let initial = FlatDeck::from(sample_cards(20));
    let mut deck_a = initial.clone();
    let mut deck_b = initial.clone();

    let mut rng_a = StdRng::seed_from_u64(999);
    let mut rng_b = StdRng::seed_from_u64(999);

    deck_a.shuffle(&mut rng_a);
    deck_b.shuffle(&mut rng_b);

    assert_eq!(deck_a, deck_b);

    let set_before: HashSet<Card> = initial[..].iter().copied().collect();
    let set_after: HashSet<Card> = deck_a[..].iter().copied().collect();
    assert_eq!(set_before, set_after);
}

#[test]
fn test_sample_without_replacement_and_non_mutating() {
    let deck = FlatDeck::from(sample_cards(10));
    let snapshot = deck.clone();

    let empty_sample = deck.sample(0);
    assert!(empty_sample.is_empty());

    let sampled = deck.sample(4);
    assert_eq!(deck, snapshot);
    assert_eq!(sampled.len(), 4);

    let unique: HashSet<Card> = sampled.iter().copied().collect();
    assert_eq!(unique.len(), 4);
    for card in sampled {
        assert!(deck[..].contains(&card));
    }
}

#[cfg(feature = "serde")]
#[test]
fn test_flat_deck_serde() {
    let deck = FlatDeck::from(sample_cards(5));
    let json = serde_json::to_string(&deck).unwrap();
    let deserialized: FlatDeck = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, deck);
}
