use std::collections::{BTreeMap, btree_map::Entry};

use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use super::rank_oracle::evaluate_oracle;
use crate::core::{
    Card, CardBitSet, CardIter, CoreRank, FlatDeck, FlatHand, Hand, Rank, Rankable, SevenCardAccum,
};

fn hand_rank(s: &str) -> Rank {
    Hand::new_from_str(s).unwrap().rank()
}

#[test]
fn test_eval_known_hands_and_tiebreakers() {
    let cases = [
        ("AsKsQsJsTs", CoreRank::StraightFlush, 10),
        ("As2s3s4s5s", CoreRank::StraightFlush, 1),
        ("AsAhAdAcKs", CoreRank::FourOfAKind, 169),
        ("AsAhAdKsKh", CoreRank::FullHouse, 156),
        ("AsKsQsJs9s", CoreRank::Flush, 1277),
        ("As2h3d4c5s", CoreRank::Straight, 1),
        ("TsJhQdKcAs", CoreRank::Straight, 10),
        ("AsAhAdKsQc", CoreRank::ThreeOfAKind, 1027),
        ("AsAhKsKhQc", CoreRank::TwoPair, 936),
        ("AsAhKsQdJc", CoreRank::OnePair, 3887),
        ("7s5h4d3c2s", CoreRank::HighCard, 47),
    ];

    for (hand_str, expected_cat, expected_value_bits) in cases {
        let hand = Hand::new_from_str(hand_str).unwrap();
        let rank = hand.rank();
        let oracle = evaluate_oracle(CardBitSet::from(hand));

        assert_eq!(rank.category(), expected_cat, "category for {hand_str}");
        assert_eq!(
            rank.value_bits(),
            expected_value_bits,
            "value_bits for {hand_str}"
        );
        assert_eq!(
            rank.category(),
            oracle.category,
            "oracle mismatch for {hand_str}"
        );
    }

    assert_eq!(hand_rank("AsKsQsJsTs"), Rank::MAX);
    assert_eq!(format!("{:?}", Rank::MAX), "StraightFlush(10)");
    assert_eq!(hand_rank("7s5h4d3c2s"), Rank::FIVE_CARD_MIN);
    assert!(hand_rank("As2s3s4s5s") < hand_rank("AsKsQsJsTs"));
    assert!(hand_rank("As2h3d4c5s") < hand_rank("TsJhQdKcAs"));

    // Wraparound invalide : K-A-2-3-4 n'est pas une quinte
    assert_eq!(hand_rank("KsAh2d3c4s").category(), CoreRank::HighCard);

    // Départages par kickers
    assert!(hand_rank("AsAhAdKsQc") > hand_rank("AsAhAdKsJc"));
    assert!(hand_rank("AsAhKsKhQc") > hand_rank("AsAhKsKhJc"));
    assert!(hand_rank("AsAhKsQdJc") > hand_rank("AsAhKsQdTc"));
    assert!(hand_rank("AsKhQdJc9s") > hand_rank("AsKhQdJc8s"));

    // Mains de force égale avec couleurs différentes
    assert_eq!(hand_rank("AsKhQdJc9s"), hand_rank("AhKdQcJs9h"));
    assert_eq!(hand_rank("AsKsQsJs9s"), hand_rank("AhKhQhJh9h"));

    // Cas particuliers 7 cartes : double brelan, triple paire et meilleure main de 5 cartes
    assert_eq!(hand_rank("KhKdKcQsQdQc2h"), hand_rank("KhKdKcQsQh"));
    assert_eq!(hand_rank("AsAdKhKdQsQd2c"), hand_rank("AsAdKhKdQs"));
    assert_eq!(hand_rank("AsKsQsJsTs2c3d"), Rank::MAX);
}

#[test]
fn test_eval_partial_hands_0_to_4_cards_against_oracle() {
    let mut rng = StdRng::seed_from_u64(0x1234_5678);
    let mut deck = FlatDeck::default();
    let mut samples = Vec::new();

    for set in [
        CardBitSet::new(),
        CardBitSet::from(Hand::new_from_str("2s").unwrap()),
        CardBitSet::from(Hand::new_from_str("As").unwrap()),
    ] {
        let rank = set.rank();
        let oracle = evaluate_oracle(set);
        assert_eq!(rank.category(), oracle.category);
        samples.push((rank, oracle));
    }

    for n in [1usize, 2, 3, 4] {
        for _ in 0..50 {
            deck.shuffle(&mut rng);
            let set: CardBitSet = deck[..n].iter().copied().collect();
            let rank = set.rank();
            let oracle = evaluate_oracle(set);
            assert_eq!(rank.category(), oracle.category);
            samples.push((rank, oracle));
        }
    }

    for (i, lhs) in samples.iter().enumerate() {
        for rhs in &samples[(i + 1)..] {
            assert_eq!(
                lhs.0.cmp(&rhs.0),
                lhs.1.cmp(&rhs.1),
                "ordering mismatch at sample {i}"
            );
        }
    }
}

#[test]
fn test_eval_all_five_card_hands_exhaustive() {
    let mut by_rank = BTreeMap::new();
    let mut cat_min = [None::<Rank>; 9];
    let mut cat_max = [None::<Rank>; 9];
    let mut total_combos = 0usize;

    for combo in CardIter::new(CardBitSet::default(), 5) {
        total_combos += 1;
        let rank = combo.rank();
        let oracle = evaluate_oracle(combo);
        let cat = rank.category();
        let cat_idx = cat as usize;

        assert_eq!(cat, oracle.category);

        match by_rank.entry(rank) {
            Entry::Vacant(e) => {
                e.insert(oracle);
            }
            Entry::Occupied(e) => {
                assert!(*e.get() == oracle);
            }
        }

        if cat_min[cat_idx].is_none_or(|m| rank < m) {
            cat_min[cat_idx] = Some(rank);
        }
        if cat_max[cat_idx].is_none_or(|m| rank > m) {
            cat_max[cat_idx] = Some(rank);
        }
    }

    let mut cat_counts = [0usize; 9];
    for &rank in by_rank.keys() {
        cat_counts[rank.category() as usize] += 1;
    }

    let expected_counts = [1277usize, 2860, 858, 858, 10, 1277, 156, 156, 10];
    assert_eq!(total_combos, 2_598_960);
    assert_eq!(by_rank.len(), 7_462);
    for (cat, &expected_count) in expected_counts.iter().enumerate() {
        let core_rank = CoreRank::from_u8(cat as u8);
        assert_eq!(cat_counts[cat], expected_count);
        assert_eq!(cat_min[cat], Some(core_rank.minimum()));
        assert_eq!(cat_max[cat], Some(core_rank.maximum()));
    }
    assert_eq!(cat_min[0], Some(Rank::FIVE_CARD_MIN));
    assert_eq!(cat_max[8], Some(Rank::MAX));

    for idx in 0..8 {
        assert!(cat_max[idx].unwrap() < cat_min[idx + 1].unwrap());
    }

    let oracle_values: Vec<_> = by_rank.values().collect();
    for pair in oracle_values.windows(2) {
        assert!(pair[0] < pair[1]);
    }
}

#[test]
fn test_eval_differential_against_oracle_5_6_7_cards() {
    let mut rng = StdRng::seed_from_u64(0x5EED_CAFE);
    let mut deck = FlatDeck::default();
    let mut samples = Vec::new();

    for n in [5usize, 6, 7] {
        for _ in 0..150 {
            deck.shuffle(&mut rng);
            let set: CardBitSet = deck[..n].iter().copied().collect();
            let rank = set.rank();
            let oracle = evaluate_oracle(set);
            assert_eq!(rank.category(), oracle.category);

            if n >= 6 {
                let best_5 = CardIter::new(set, 5).map(|c| c.rank()).max().unwrap();
                assert_eq!(rank, best_5);
            }

            samples.push((rank, oracle));
        }
    }

    for (i, lhs) in samples.iter().enumerate() {
        for rhs in &samples[(i + 1)..] {
            assert_eq!(
                lhs.0.cmp(&rhs.0),
                lhs.1.cmp(&rhs.1),
                "ordering mismatch at sample {i}"
            );
        }
    }
}

#[test]
fn test_rankable_containers_agree() {
    let cards: Vec<Card> = FlatHand::new_from_str("AsKhQdJcTs").unwrap()[..].to_vec();
    let slice: &[Card] = &cards;
    let slice_ref: &&[Card] = &slice;
    let hand = Hand::new_with_cards(cards.clone());
    let flat_hand = FlatHand::new_with_cards(cards.clone());
    let flat_deck = FlatDeck::from(cards.clone());
    let bitset: CardBitSet = cards.iter().copied().collect();

    let mut accum = SevenCardAccum::new();
    for &c in &cards {
        accum.add(c);
    }

    let expected = hand.rank();
    assert_eq!(flat_hand.rank(), expected);
    assert_eq!(flat_deck.rank(), expected);
    assert_eq!(bitset.rank(), expected);
    assert_eq!(cards.rank(), expected);
    assert_eq!(slice.rank(), expected);
    assert_eq!(<[Card] as Rankable>::rank(slice), expected);
    assert_eq!(<&[Card] as Rankable>::rank(slice_ref), expected);
    assert_eq!(accum.rank(), expected);
    assert_eq!(Rankable::rank(&accum), expected);
}

#[test]
fn test_seven_card_accum_size_traits_and_order_invariance() {
    assert_eq!(std::mem::size_of::<SevenCardAccum>(), 16);
    assert_eq!(SevenCardAccum::default(), SevenCardAccum::new());
    assert!(SevenCardAccum::new().is_empty());
    assert_eq!(SevenCardAccum::new().len(), 0);

    let cards: Vec<Card> = FlatHand::new_from_str("AsKsQs2d3c4h7s").unwrap()[..].to_vec();
    let mut via_add_method = SevenCardAccum::new();
    let mut via_add_assign = SevenCardAccum::default();

    for &c in &cards {
        via_add_method.add(c);
        via_add_assign += c;
    }
    let via_add = cards
        .iter()
        .copied()
        .fold(SevenCardAccum::new(), |acc, c| acc + c);

    assert_eq!(via_add_method.len(), 7);
    assert!(!via_add_method.is_empty());
    assert_eq!(via_add_method, via_add_assign);
    assert_eq!(via_add_method, via_add);
    assert_eq!(via_add_method.rank(), cards.rank());

    // Réutilisation et indépendance par Copy / Clone
    let board = FlatHand::new_from_str("AsKsQs2d3c").unwrap();
    let mut base = SevenCardAccum::new();
    for &c in &board[..] {
        base += c;
    }
    let copied = base;
    let cloned = base;
    let h1 = copied + Card::try_from("Js").unwrap() + Card::try_from("Ts").unwrap();
    let h2 = cloned + Card::try_from("2h").unwrap() + Card::try_from("2s").unwrap();

    assert_eq!(base.len(), 5);
    assert_eq!(base.rank(), board.rank());
    assert_eq!(h1.rank(), Rank::MAX);
    assert_eq!(h2.rank().category(), CoreRank::ThreeOfAKind);
    assert_eq!(h2.rank(), hand_rank("AsKsQs2d3c2h2s"));

    // Invariance à l'ordre d'insertion
    let mut rng = StdRng::seed_from_u64(0xCAFE_BABE);
    let mut permuted = cards.clone();
    for _ in 0..20 {
        permuted.shuffle(&mut rng);
        let acc = permuted
            .iter()
            .copied()
            .fold(SevenCardAccum::new(), |a, c| a + c);
        assert_eq!(acc, via_add_method);
        assert_eq!(acc.rank(), via_add_method.rank());
    }
}

#[test]
#[should_panic(expected = "duplicate card added")]
fn test_seven_card_accum_rejects_duplicate_card() {
    let mut acc = SevenCardAccum::new();
    let ace_spade = Card::try_from("As").unwrap();
    acc.add(ace_spade);
    acc.add(ace_spade);
}

#[test]
#[should_panic(expected = "cannot evaluate more than 7 cards")]
fn test_seven_card_accum_rejects_more_than_seven_cards() {
    let cards: Vec<Card> = CardBitSet::default().into_iter().take(8).collect();
    let mut acc = SevenCardAccum::new();
    for c in cards {
        acc.add(c);
    }
}

#[test]
#[should_panic(expected = "duplicate card added")]
fn test_eval_slice_rejects_duplicate_card() {
    let ace_spade = Card::try_from("As").unwrap();
    let cards = vec![ace_spade, ace_spade];
    let _ = cards.rank();
}

#[test]
#[should_panic(expected = "cannot evaluate more than 7 cards")]
fn test_eval_rejects_more_than_seven_cards() {
    let hand = Hand::new_from_str("AsKsQsJsTs9s8s7s").unwrap();
    let _ = hand.rank();
}
