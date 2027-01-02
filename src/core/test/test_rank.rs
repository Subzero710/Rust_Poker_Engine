use std::collections::HashSet;

use crate::core::{CoreRank, Hand, Rank, Rankable};

#[test]
fn test_core_rank_variants_and_display() {
    let expected = [
        (0u8, CoreRank::HighCard, "High Card"),
        (1, CoreRank::OnePair, "One Pair"),
        (2, CoreRank::TwoPair, "Two Pair"),
        (3, CoreRank::ThreeOfAKind, "Three of a Kind"),
        (4, CoreRank::Straight, "Straight"),
        (5, CoreRank::Flush, "Flush"),
        (6, CoreRank::FullHouse, "Full House"),
        (7, CoreRank::FourOfAKind, "Four of a Kind"),
        (8, CoreRank::StraightFlush, "Straight Flush"),
    ];

    for (raw, rank, label) in expected {
        assert_eq!(CoreRank::from_u8(raw), rank);
        assert_eq!(rank as u8, raw);
        assert_eq!(rank.to_string(), label);
    }

    for pair in expected.windows(2) {
        assert!(pair[0].1 < pair[1].1);
    }
}

#[test]
#[should_panic(expected = "invalid CoreRank category encoding")]
fn test_core_rank_from_invalid_u8_panics() {
    let _ = CoreRank::from_u8(9);
}

#[test]
fn test_rank_debug_display_and_raw_roundtrip() {
    assert_eq!(std::mem::size_of::<Rank>(), std::mem::size_of::<u16>());

    for cat in 0u8..=8 {
        let raw = (u16::from(cat) << 12) | 1;
        let rank = Rank::from_raw(raw);
        let expected_cat = CoreRank::from_u8(cat);

        assert_eq!(rank.to_raw(), raw);
        assert_eq!(u16::from(rank), raw);
        assert_eq!(rank.category(), expected_cat);
        assert_eq!(CoreRank::from(rank), expected_cat);
        assert_eq!(rank.value_bits(), 1);
        assert_eq!(format!("{rank:?}"), format!("{expected_cat:?}(1)"));
        assert_eq!(rank.to_string(), expected_cat.to_string());
    }
}

#[test]
fn test_rank_category_floors_and_min_max() {
    let floors = [
        (CoreRank::HighCard, Rank::HIGH_CARD_MIN),
        (CoreRank::OnePair, Rank::ONE_PAIR_MIN),
        (CoreRank::TwoPair, Rank::TWO_PAIR_MIN),
        (CoreRank::ThreeOfAKind, Rank::THREE_OF_A_KIND_MIN),
        (CoreRank::Straight, Rank::STRAIGHT_MIN),
        (CoreRank::Flush, Rank::FLUSH_MIN),
        (CoreRank::FullHouse, Rank::FULL_HOUSE_MIN),
        (CoreRank::FourOfAKind, Rank::FOUR_OF_A_KIND_MIN),
        (CoreRank::StraightFlush, Rank::STRAIGHT_FLUSH_MIN),
    ];

    for (idx, &(cat, floor)) in floors.iter().enumerate() {
        let expected_raw = (idx as u16) << 12;
        assert_eq!(floor.to_raw(), expected_raw);
        assert_eq!(floor.category(), cat);
        assert_eq!(floor.value_bits(), 0);
        assert!(floor < cat.minimum());
        assert!(cat.minimum() < cat.maximum());
        assert_eq!(cat.minimum().category(), cat);
        assert_eq!(cat.maximum().category(), cat);
    }

    for pair in floors.windows(2) {
        let (low_cat, _) = pair[0];
        let (high_cat, high_floor) = pair[1];
        assert!(low_cat.maximum() < high_floor);
        assert!(low_cat.maximum() < high_cat.minimum());
    }

    assert_eq!(CoreRank::HighCard.minimum(), Rank::FIVE_CARD_MIN);
    assert_eq!(CoreRank::StraightFlush.maximum(), Rank::MAX);
}

#[test]
fn test_rank_category_ordering_equality_and_hash() {
    let ordered = [
        Hand::new_from_str("7s5h4d3c2s").unwrap().rank(),
        Hand::new_from_str("2s2h3c4d5h").unwrap().rank(),
        Hand::new_from_str("2s2h3c3d4h").unwrap().rank(),
        Hand::new_from_str("2s2h2d3c4h").unwrap().rank(),
        Hand::new_from_str("As2h3d4c5s").unwrap().rank(),
        Hand::new_from_str("AsKsQsJs9s").unwrap().rank(),
        Hand::new_from_str("2s2h2d3c3s").unwrap().rank(),
        Hand::new_from_str("2s2h2d2c3s").unwrap().rank(),
        Hand::new_from_str("As2s3s4s5s").unwrap().rank(),
        Hand::new_from_str("AsKsQsJsTs").unwrap().rank(),
    ];

    for pair in ordered.windows(2) {
        assert!(pair[0] < pair[1]);
    }

    let flush_spades = Hand::new_from_str("AsKsQsJs9s").unwrap().rank();
    let flush_hearts = Hand::new_from_str("AhKhQhJh9h").unwrap().rank();
    assert_eq!(flush_spades, flush_hearts);

    let mut set = HashSet::new();
    set.insert(flush_spades);
    assert!(set.contains(&flush_hearts));
    assert_eq!(set.len(), 1);
}

#[test]
#[should_panic(expected = "invalid CoreRank category encoding")]
fn test_invalid_category_encoding_panics() {
    let _ = Rank::from_raw(9 << 12).category();
}

#[test]
fn test_rank_boundaries_and_partial_hands() {
    let empty = Hand::new().rank();
    let low_one = Hand::new_from_str("2s").unwrap().rank();
    let high_one = Hand::new_from_str("As").unwrap().rank();
    let two = Hand::new_from_str("AsKh").unwrap().rank();
    let weakest_five = Hand::new_from_str("7s5h4d3c2s").unwrap().rank();

    assert!(empty < low_one);
    assert!(low_one < Rank::FIVE_CARD_MIN);
    assert!(high_one > Rank::FIVE_CARD_MIN);
    assert!(two > high_one);
    assert_eq!(weakest_five, Rank::FIVE_CARD_MIN);
    assert!(Rank::FIVE_CARD_MIN < Rank::MAX);
}

#[cfg(feature = "serde")]
#[test]
fn test_rank_and_core_rank_serde() {
    let cases = [
        (CoreRank::HighCard, "\"HighCard\""),
        (CoreRank::OnePair, "\"OnePair\""),
        (CoreRank::TwoPair, "\"TwoPair\""),
        (CoreRank::ThreeOfAKind, "\"ThreeOfAKind\""),
        (CoreRank::Straight, "\"Straight\""),
        (CoreRank::Flush, "\"Flush\""),
        (CoreRank::FullHouse, "\"FullHouse\""),
        (CoreRank::FourOfAKind, "\"FourOfAKind\""),
        (CoreRank::StraightFlush, "\"StraightFlush\""),
    ];

    for (cat, expected_json) in cases {
        let json = serde_json::to_string(&cat).unwrap();
        assert_eq!(json, expected_json);
        assert_eq!(serde_json::from_str::<CoreRank>(&json).unwrap(), cat);
    }

    assert!(serde_json::from_str::<CoreRank>("\"InvalidRank\"").is_err());

    for rank in [Rank::FIVE_CARD_MIN, Rank::MAX] {
        let json = serde_json::to_string(&rank).unwrap();
        assert_eq!(json, rank.to_raw().to_string());
        assert_eq!(serde_json::from_str::<Rank>(&json).unwrap(), rank);
    }
}

#[cfg(feature = "serde")]
#[test]
#[should_panic(expected = "invalid CoreRank category encoding")]
fn test_deserialized_invalid_category_panics() {
    let invalid_raw = 9u16 << 12;
    let rank: Rank = serde_json::from_str(&invalid_raw.to_string()).unwrap();
    assert_eq!(rank.to_raw(), invalid_raw);
    let _ = rank.category();
}
