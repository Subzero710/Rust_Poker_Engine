use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::core::card_bit_set::{CARD_MASK, TOTAL_CARDS, pdep};
use crate::core::{Card, CardBitSet, FlatDeck, Suit, Value};

#[test]
fn test_empty_set() {
    let set = CardBitSet::new();
    assert!(set.is_empty());
    assert_eq!(set.count(), 0);
    assert_eq!(set.to_u64(), 0);
}

#[test]
fn test_default_full_set() {
    let set = CardBitSet::default();
    assert!(!set.is_empty());
    assert_eq!(set.count(), TOTAL_CARDS);
    assert_eq!(set.to_u64(), CARD_MASK);
}

#[test]
fn test_all_cards_representable() {
    let mut set = CardBitSet::new();
    for suit in Suit::suits() {
        for value in Value::values() {
            let card = Card::new(value, suit);
            assert!(!set.contains(card));
            set.insert(card);
            assert!(set.contains(card));
        }
    }
    assert_eq!(set.count(), TOTAL_CARDS);
}

#[test]
fn test_insertion_and_duplicates() {
    let mut set = CardBitSet::new();
    let card = Card::new(Value::Ace, Suit::Spade);

    set.insert(card);
    assert_eq!(set.count(), 1);
    assert!(set.contains(card));

    set.insert(card);
    assert_eq!(set.count(), 1);
}

#[test]
fn test_removal_and_absent_card() {
    let mut set = CardBitSet::new();
    let card1 = Card::new(Value::Ace, Suit::Spade);
    let card2 = Card::new(Value::King, Suit::Heart);

    set.insert(card1);
    set.remove(card2);
    assert_eq!(set.count(), 1);
    assert!(set.contains(card1));

    set.remove(card1);
    assert_eq!(set.count(), 0);
    assert!(!set.contains(card1));
}

#[test]
fn test_clear() {
    let mut set = CardBitSet::default();
    assert_eq!(set.count(), TOTAL_CARDS);

    set.clear();
    assert!(set.is_empty());
    assert_eq!(set.count(), 0);
}

#[test]
fn test_iter_empty() {
    let set = CardBitSet::new();
    let mut iter = set.into_iter();
    assert_eq!(iter.next(), None);
}

#[test]
fn test_iter_single_and_multi_card() {
    let card1 = Card::new(Value::Two, Suit::Club);
    let card2 = Card::new(Value::Ace, Suit::Spade);

    let mut set = CardBitSet::new();
    set.insert(card1);
    set.insert(card2);

    let collected: Vec<Card> = set.into_iter().collect();
    assert_eq!(collected.len(), 2);
    assert!(collected.contains(&card1));
    assert!(collected.contains(&card2));
}

#[test]
fn test_iter_unique_cards() {
    let full_set = CardBitSet::default();
    let cards: Vec<Card> = full_set.into_iter().collect();
    assert_eq!(cards.len(), TOTAL_CARDS);

    let mut set_check = CardBitSet::new();
    for card in cards {
        assert!(!set_check.contains(card));
        set_check.insert(card);
    }
    assert_eq!(set_check.count(), TOTAL_CARDS);
}

#[test]
fn test_from_iterator() {
    let cards = vec![
        Card::new(Value::Ace, Suit::Spade),
        Card::new(Value::Ace, Suit::Spade),
        Card::new(Value::King, Suit::Heart),
    ];

    let set: CardBitSet = cards.into_iter().collect();
    assert_eq!(set.count(), 2);
    assert!(set.contains(Card::new(Value::Ace, Suit::Spade)));
    assert!(set.contains(Card::new(Value::King, Suit::Heart)));
}

#[test]
fn test_set_operations() {
    let card1 = Card::new(Value::Ace, Suit::Spade);
    let card2 = Card::new(Value::King, Suit::Heart);
    let card3 = Card::new(Value::Queen, Suit::Diamond);

    let mut set_a = CardBitSet::new();
    set_a.insert(card1);
    set_a.insert(card2);

    let mut set_b = CardBitSet::new();
    set_b.insert(card2);
    set_b.insert(card3);

    let union_set = set_a | set_b;
    assert_eq!(union_set.count(), 3);
    assert!(union_set.contains(card1));
    assert!(union_set.contains(card2));
    assert!(union_set.contains(card3));

    let mut union_assign = set_a;
    union_assign |= set_b;
    assert_eq!(union_assign, union_set);

    let inter_set = set_a & set_b;
    assert_eq!(inter_set.count(), 1);
    assert!(inter_set.contains(card2));

    let mut inter_assign = set_a;
    inter_assign &= set_b;
    assert_eq!(inter_assign, inter_set);

    let xor_set = set_a ^ set_b;
    assert_eq!(xor_set.count(), 2);
    assert!(xor_set.contains(card1));
    assert!(xor_set.contains(card3));
    assert!(!xor_set.contains(card2));

    let mut xor_assign = set_a;
    xor_assign ^= set_b;
    assert_eq!(xor_assign, xor_set);
}

#[test]
fn test_complement() {
    let empty = CardBitSet::new();
    let full = CardBitSet::default();

    assert_eq!(!empty, full);
    assert_eq!(!full, empty);

    let mut partial = CardBitSet::new();
    let card = Card::new(Value::Ace, Suit::Spade);
    partial.insert(card);

    let comp = !partial;
    assert_eq!(comp.count(), TOTAL_CARDS - 1);
    assert!(!comp.contains(card));
}

#[test]
fn test_raw_u64_roundtrip_and_pdep() {
    let mut set = CardBitSet::new();
    let ace_spades = Card::new(Value::Ace, Suit::Spade);
    let king_hearts = Card::new(Value::King, Suit::Heart);
    set.insert(ace_spades);
    set.insert(king_hearts);

    let raw = set.to_u64();
    let restored = CardBitSet::from_u64(raw);
    assert_eq!(restored, set);

    let with_high_bits = CardBitSet::from_u64(u64::MAX);
    assert_eq!(with_high_bits.count(), TOTAL_CARDS);
    assert_eq!(with_high_bits.to_u64(), CARD_MASK);

    assert_eq!(pdep(0b101, 0b1010_1010), 0b0010_0010);
    assert_eq!(pdep(0b000, 0b1111_1111), 0);
    assert_eq!(pdep(0b111, 0b0001_0101), 0b0001_0101);
}

#[test]
fn test_card_bitwise_ops_and_debug() {
    let empty = CardBitSet::new();
    assert_eq!(format!("{empty:?}"), "{}");

    let c1 = Card::new(Value::Ace, Suit::Spade);
    let c2 = Card::new(Value::King, Suit::Heart);

    let single = empty | c1;
    assert_eq!(format!("{single:?}"), "{Card(As)}");

    let mut s = CardBitSet::new();
    s |= c1;
    s |= c2;
    assert_eq!(s.count(), 2);

    let s_xor = s ^ c1;
    assert_eq!(s_xor.count(), 1);
    assert!(!s_xor.contains(c1));
    assert!(s_xor.contains(c2));

    let mut s_xor_assign = s;
    s_xor_assign ^= c2;
    assert_eq!(s_xor_assign.count(), 1);
    assert!(s_xor_assign.contains(c1));
    assert!(!s_xor_assign.contains(c2));
}

#[test]
fn test_sample_one() {
    let mut rng = StdRng::seed_from_u64(42);

    let empty = CardBitSet::new();
    assert_eq!(empty.sample_one(&mut rng), None);

    let only = Card::new(Value::Queen, Suit::Diamond);
    let single = CardBitSet::new() | only;
    for _ in 0..10 {
        assert_eq!(single.sample_one(&mut rng), Some(only));
    }
    assert_eq!(single.count(), 1);

    let c1 = Card::new(Value::Two, Suit::Spade);
    let c2 = Card::new(Value::Seven, Suit::Club);
    let c3 = Card::new(Value::Ace, Suit::Diamond);
    let subset = CardBitSet::new() | c1 | c2 | c3;
    let snapshot = subset;

    let mut sampled = HashSet::new();
    for _ in 0..200 {
        let card = subset.sample_one(&mut rng).unwrap();
        assert!(subset.contains(card));
        sampled.insert(card);
    }
    assert_eq!(subset, snapshot);
    assert_eq!(sampled.len(), 3);
}

#[test]
fn test_flat_deck_conversions() {
    let c1 = Card::new(Value::Ace, Suit::Spade);
    let c2 = Card::new(Value::King, Suit::Heart);
    let flat = FlatDeck::from(vec![c1, c2, c1]);

    let from_ref = CardBitSet::from(&flat);
    assert_eq!(from_ref.count(), 2);
    assert!(from_ref.contains(c1));
    assert!(from_ref.contains(c2));

    let from_owned = CardBitSet::from(flat);
    assert_eq!(from_owned, from_ref);

    let back_to_flat = FlatDeck::from(from_owned);
    assert_eq!(back_to_flat.len(), 2);
}

#[cfg(feature = "serde")]
#[test]
fn test_card_bit_set_serde() {
    let set = CardBitSet::new()
        | Card::new(Value::Ace, Suit::Spade)
        | Card::new(Value::King, Suit::Heart);
    let json = serde_json::to_string(&set).unwrap();
    let parsed: Vec<String> = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.len(), 2);

    let deserialized: CardBitSet = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, set);
}
