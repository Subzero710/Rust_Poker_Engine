use std::collections::HashSet;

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
fn test_from_non_empty_deck_preserves_exact_card_set() {
    let cards = sample_cards(5);
    let mut source = Deck::new();
    for &card in &cards {
        source.insert(card);
    }

    let mut flat = FlatDeck::from(source);
    assert_eq!(flat.len(), cards.len());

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

    let mut actual = HashSet::new();
    while let Some(card) = flat.deal() {
        assert!(actual.insert(card));
    }

    let expected: HashSet<Card> = CardBitSet::default().into_iter().collect();
    assert_eq!(actual, expected);
}
