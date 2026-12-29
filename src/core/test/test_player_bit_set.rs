use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::panic;

use crate::core::{ActivePlayerBitSetIter, PlayerBitSet};

const MAX_PLAYERS: usize = u16::BITS as usize;

fn hash_value<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

fn player_set(indices: &[usize]) -> PlayerBitSet {
    let mut players = PlayerBitSet::default();
    for &idx in indices {
        players.enable(idx);
    }
    players
}

#[test]
fn test_new_zero_players() {
    let players = PlayerBitSet::new(0);

    assert_eq!(players.count(), 0);
    assert!(players.empty());
    assert_eq!(players.empty(), players.count() == 0);
    for idx in 0..MAX_PLAYERS {
        assert!(!players.get(idx));
    }
}

#[test]
fn test_new_one_player() {
    let players = PlayerBitSet::new(1);

    assert_eq!(players.count(), 1);
    assert!(!players.empty());
    assert!(players.get(0));
    for idx in 1..MAX_PLAYERS {
        assert!(!players.get(idx));
    }
}

#[test]
fn test_new_every_valid_player_count() {
    for count in 0..=MAX_PLAYERS {
        let players = PlayerBitSet::new(count);

        assert_eq!(players.count(), count);
        assert_eq!(players.empty(), count == 0);
        for idx in 0..MAX_PLAYERS {
            assert_eq!(players.get(idx), idx < count);
        }
    }
}

#[test]
fn test_new_max_capacity_without_overflow() {
    let players = PlayerBitSet::new(MAX_PLAYERS);

    assert_eq!(players.count(), MAX_PLAYERS);
    assert!(!players.empty());
    for idx in 0..MAX_PLAYERS {
        assert!(players.get(idx));
    }
}

#[test]
fn test_new_invalid_player_counts_panic() {
    for invalid_count in [MAX_PLAYERS + 1, MAX_PLAYERS + 2, 32, 64, usize::MAX] {
        let result = panic::catch_unwind(|| PlayerBitSet::new(invalid_count));
        assert!(
            result.is_err(),
            "PlayerBitSet::new({invalid_count}) must panic"
        );
    }
}

#[test]
fn test_default_is_empty_and_matches_new_zero() {
    let default_players = PlayerBitSet::default();
    let zero_players = PlayerBitSet::new(0);

    assert_eq!(default_players, zero_players);
    assert_eq!(default_players.count(), 0);
    assert!(default_players.empty());
}

#[test]
fn test_enable_and_disable_idempotence_and_isolation() {
    let mut players = player_set(&[1, 5]);
    assert_eq!(players.count(), 2);

    players.enable(3);
    assert!(players.get(1));
    assert!(players.get(3));
    assert!(players.get(5));
    assert!(!players.get(0));
    assert!(!players.get(4));
    assert_eq!(players.count(), 3);

    players.enable(3);
    assert!(players.get(3));
    assert_eq!(players.count(), 3);

    players.disable(1);
    assert!(!players.get(1));
    assert!(players.get(3));
    assert!(players.get(5));
    assert_eq!(players.count(), 2);

    players.disable(1);
    assert!(!players.get(1));
    assert!(players.get(3));
    assert!(players.get(5));
    assert_eq!(players.count(), 2);
}

#[test]
fn test_enable_and_disable_highest_valid_index() {
    let last_idx = MAX_PLAYERS - 1;
    let mut players = PlayerBitSet::default();

    players.enable(last_idx);
    assert!(players.get(last_idx));
    assert!(!players.get(0));
    assert!(!players.get(last_idx - 1));
    assert_eq!(players.count(), 1);
    assert!(!players.empty());

    players.disable(last_idx);
    assert!(!players.get(last_idx));
    assert_eq!(players.count(), 0);
    assert!(players.empty());
}

#[test]
fn test_get_does_not_modify_set() {
    let players = player_set(&[0, 2, 15]);
    let snapshot = players;

    assert!(players.get(0));
    assert!(!players.get(1));
    assert!(players.get(2));
    assert!(!players.get(14));
    assert!(players.get(15));

    assert_eq!(players, snapshot);
}

#[test]
fn test_invalid_indices_panic() {
    for invalid_idx in [MAX_PLAYERS, MAX_PLAYERS + 1, 32, 64, usize::MAX] {
        let enable_result = panic::catch_unwind(|| {
            let mut players = PlayerBitSet::default();
            players.enable(invalid_idx);
        });
        assert!(enable_result.is_err(), "enable({invalid_idx}) must panic");

        let disable_result = panic::catch_unwind(|| {
            let mut players = PlayerBitSet::new(MAX_PLAYERS);
            players.disable(invalid_idx);
        });
        assert!(disable_result.is_err(), "disable({invalid_idx}) must panic");

        let get_result = panic::catch_unwind(|| {
            let players = PlayerBitSet::default();
            players.get(invalid_idx)
        });
        assert!(get_result.is_err(), "get({invalid_idx}) must panic");
    }
}

#[test]
fn test_count_and_empty_consistency_across_mutations() {
    let mut players = PlayerBitSet::default();
    assert_eq!(players.count(), 0);
    assert_eq!(players.empty(), players.count() == 0);

    for (expected_count, idx) in [4, 0, 15, 2].into_iter().enumerate() {
        players.enable(idx);
        assert_eq!(players.count(), expected_count + 1);
        assert_eq!(players.empty(), players.count() == 0);
    }

    for (remaining, idx) in [2, 15, 0, 4].into_iter().rev().enumerate().rev() {
        players.disable(idx);
        assert_eq!(players.count(), remaining);
        assert_eq!(players.empty(), players.count() == 0);
    }
}

#[test]
fn test_ones_empty_set() {
    let players = PlayerBitSet::default();
    let mut iter: ActivePlayerBitSetIter = players.ones();

    assert_eq!(iter.next(), None);
    assert_eq!(iter.next(), None);
}

#[test]
fn test_ones_full_set() {
    let players = PlayerBitSet::new(MAX_PLAYERS);
    let mut iter = players.ones();
    let collected: Vec<usize> = iter.by_ref().collect();
    let expected: Vec<usize> = (0..MAX_PLAYERS).collect();

    assert_eq!(collected, expected);
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next(), None);
}

#[test]
fn test_ones_non_consecutive_ascending_and_unique() {
    let cases: [(&[usize], &[usize]); 5] = [
        (&[4, 0, 2], &[0, 2, 4]),
        (&[15, 0, 7, 3], &[0, 3, 7, 15]),
        (&[9, 1, 14, 1, 4], &[1, 4, 9, 14]),
        (&[15], &[15]),
        (&[0], &[0]),
    ];

    for (enabled, expected) in cases {
        let players = player_set(enabled);
        let mut iter = players.ones();
        let collected: Vec<usize> = iter.by_ref().collect();

        assert_eq!(collected, expected);
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
        assert_eq!(players, player_set(enabled));
    }
}

#[test]
fn test_ones_state_independent_from_original_set() {
    let mut players = player_set(&[0, 2, 4]);
    let mut iter = players.ones();

    assert_eq!(iter.next(), Some(0));

    players.disable(2);
    players.enable(15);

    assert_eq!(iter.next(), Some(2));
    assert_eq!(iter.next(), Some(4));
    assert_eq!(iter.next(), None);

    assert_eq!(players.ones().collect::<Vec<_>>(), vec![0, 4, 15]);
}

#[test]
fn test_union_cases() {
    let cases: [(&[usize], &[usize], &[usize]); 5] = [
        (&[], &[], &[]),
        (&[], &[1, 3], &[1, 3]),
        (&[0, 2], &[1, 3], &[0, 1, 2, 3]),
        (&[0, 2], &[1, 2], &[0, 1, 2]),
        (&[2, 5, 15], &[2, 5, 15], &[2, 5, 15]),
    ];

    for (lhs_indices, rhs_indices, expected_indices) in cases {
        let lhs = player_set(lhs_indices);
        let rhs = player_set(rhs_indices);
        let expected = player_set(expected_indices);

        let union = lhs | rhs;

        assert_eq!(union, expected);
        assert_eq!(lhs, player_set(lhs_indices));
        assert_eq!(rhs, player_set(rhs_indices));
    }
}

#[test]
fn test_intersection_cases() {
    let cases: [(&[usize], &[usize], &[usize]); 5] = [
        (&[], &[], &[]),
        (&[], &[1, 3], &[]),
        (&[0, 2], &[1, 3], &[]),
        (&[0, 2], &[1, 2], &[2]),
        (&[2, 5, 15], &[2, 5, 15], &[2, 5, 15]),
    ];

    for (lhs_indices, rhs_indices, expected_indices) in cases {
        let lhs = player_set(lhs_indices);
        let rhs = player_set(rhs_indices);
        let expected = player_set(expected_indices);

        let intersection = lhs & rhs;

        assert_eq!(intersection, expected);
        assert_eq!(lhs, player_set(lhs_indices));
        assert_eq!(rhs, player_set(rhs_indices));
    }
}

#[test]
fn test_equality_and_hash_independent_of_mutation_order() {
    let set_a = player_set(&[0, 2, 7]);

    let mut set_b = PlayerBitSet::default();
    set_b.enable(7);
    set_b.enable(5);
    set_b.enable(2);
    set_b.disable(5);
    set_b.enable(0);

    let set_c = player_set(&[0, 2]);

    assert_eq!(set_a, set_b);
    assert_eq!(hash_value(&set_a), hash_value(&set_b));
    assert_ne!(set_a, set_c);
}

#[test]
fn test_clone_and_copy_semantics() {
    let mut original = player_set(&[0, 2]);
    let cloned = clone_value(&original);
    let copied = original;

    original.enable(5);

    assert_eq!(cloned, player_set(&[0, 2]));
    assert_eq!(copied, player_set(&[0, 2]));
    assert_eq!(cloned, copied);
    assert_ne!(original, cloned);
    assert_ne!(original, copied);
}

#[test]
fn test_display_and_debug_formatting() {
    let cases = [
        (
            PlayerBitSet::default(),
            "[________________]",
            "PlayerBitSet[________________]",
        ),
        (
            player_set(&[0, 2]),
            "[A_A_____________]",
            "PlayerBitSet[A_A_____________]",
        ),
        (
            player_set(&[15]),
            "[_______________A]",
            "PlayerBitSet[_______________A]",
        ),
        (
            PlayerBitSet::new(MAX_PLAYERS),
            "[AAAAAAAAAAAAAAAA]",
            "PlayerBitSet[AAAAAAAAAAAAAAAA]",
        ),
    ];

    for (players, expected_display, expected_debug) in cases {
        assert_eq!(format!("{players}"), expected_display);
        assert_eq!(format!("{players:?}"), expected_debug);
    }
}

#[cfg(feature = "serde")]
#[test]
fn test_serde_serialization_and_round_trip() {
    let cases = [
        (player_set(&[]), r#"{"set":0}"#, 0u16),
        (player_set(&[0, 2]), r#"{"set":5}"#, 5u16),
        (PlayerBitSet::new(MAX_PLAYERS), r#"{"set":65535}"#, u16::MAX),
    ];

    for (players, expected_json, expected_raw) in cases {
        let json = serde_json::to_string(&players).unwrap();
        assert_eq!(json, expected_json);
        assert_eq!(
            serde_json::to_value(players).unwrap(),
            serde_json::json!({ "set": expected_raw })
        );

        let deserialized: PlayerBitSet = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, players);
    }

    let from_spaced: PlayerBitSet = serde_json::from_str(r#"{"set": 5}"#).unwrap();
    assert_eq!(from_spaced, player_set(&[0, 2]));
}
