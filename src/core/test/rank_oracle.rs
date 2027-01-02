use crate::core::{Card, CardBitSet, CoreRank, Suit, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct OracleRank {
    pub(crate) category: CoreRank,
    pub(crate) tiebreak: [u8; 5],
}

fn find_straight_high(mask: u16) -> Option<u8> {
    for high in (4..=12).rev() {
        let straight_mask = 0x1Fu16 << (high - 4);
        if (mask & straight_mask) == straight_mask {
            return Some(high + 1);
        }
    }
    let wheel_mask = (1u16 << 12) | 0b1111u16;
    if (mask & wheel_mask) == wheel_mask {
        return Some(4); // Five-high straight (A-2-3-4-5)
    }
    None
}

fn eval_flush_mask(mask: u16) -> OracleRank {
    if let Some(high) = find_straight_high(mask) {
        return OracleRank {
            category: CoreRank::StraightFlush,
            tiebreak: [high, 0, 0, 0, 0],
        };
    }

    let mut tiebreak = [0u8; 5];
    let mut idx = 0;
    for v in (0..Value::values().len()).rev() {
        if (mask & (1u16 << v)) != 0 {
            tiebreak[idx] = v as u8 + 1;
            idx += 1;
            if idx == 5 {
                break;
            }
        }
    }

    OracleRank {
        category: CoreRank::Flush,
        tiebreak,
    }
}

pub(crate) fn evaluate_oracle(cards: CardBitSet) -> OracleRank {
    let total = cards.count();
    assert!(total <= 7, "oracle supports at most 7 cards, got {total}");

    let mut rank_counts = [0u8; 13];
    let mut suit_masks = [0u16; 4];
    let mut present_mask = 0u16;

    for card in cards {
        let v = usize::from(u8::from(card.value));
        let s = usize::from(u8::from(card.suit));
        rank_counts[v] += 1;
        suit_masks[s] |= 1u16 << v;
        present_mask |= 1u16 << v;
    }

    let mut best_flush: Option<OracleRank> = None;
    for &mask in &suit_masks {
        if mask.count_ones() >= 5 {
            let r = eval_flush_mask(mask);
            if best_flush.is_none_or(|b| r > b) {
                best_flush = Some(r);
            }
        }
    }

    if let Some(fr) = best_flush
        && fr.category == CoreRank::StraightFlush
    {
        return fr;
    }

    let mut quads = Vec::new();
    let mut trips = Vec::new();
    let mut pairs = Vec::new();
    let mut singles = Vec::new();

    for (v, &c) in rank_counts.iter().enumerate().rev() {
        match c {
            4 => quads.push(v as u8 + 1),
            3 => trips.push(v as u8 + 1),
            2 => pairs.push(v as u8 + 1),
            1 => singles.push(v as u8 + 1),
            0 => {}
            _ => unreachable!("duplicate card count {c}"),
        }
    }

    if let Some(&q) = quads.first() {
        let kicker = (0..13)
            .rev()
            .find(|&v| rank_counts[v] > 0 && (v as u8 + 1) != q)
            .map_or(0, |v| v as u8 + 1);
        return OracleRank {
            category: CoreRank::FourOfAKind,
            tiebreak: [q, kicker, 0, 0, 0],
        };
    }

    if let Some(&t) = trips.first() {
        let second = trips.get(1).or_else(|| pairs.first()).copied();
        if let Some(p) = second {
            return OracleRank {
                category: CoreRank::FullHouse,
                tiebreak: [t, p, 0, 0, 0],
            };
        }
    }

    if let Some(fr) = best_flush {
        return fr;
    }

    if let Some(high) = find_straight_high(present_mask) {
        return OracleRank {
            category: CoreRank::Straight,
            tiebreak: [high, 0, 0, 0, 0],
        };
    }

    if let Some(&t) = trips.first() {
        let mut tb = [t, 0, 0, 0, 0];
        for (idx, &s) in (1..).zip(singles.iter()).take(2) {
            tb[idx] = s;
        }
        return OracleRank {
            category: CoreRank::ThreeOfAKind,
            tiebreak: tb,
        };
    }

    if pairs.len() >= 2 {
        let p1 = pairs[0];
        let p2 = pairs[1];
        let kicker = (0..13)
            .rev()
            .find(|&v| {
                let rv = v as u8 + 1;
                rank_counts[v] > 0 && rv != p1 && rv != p2
            })
            .map_or(0, |v| v as u8 + 1);
        return OracleRank {
            category: CoreRank::TwoPair,
            tiebreak: [p1, p2, kicker, 0, 0],
        };
    }

    if let Some(&p) = pairs.first() {
        let mut tb = [p, 0, 0, 0, 0];
        for (idx, &s) in (1..).zip(singles.iter()).take(3) {
            tb[idx] = s;
        }
        return OracleRank {
            category: CoreRank::OnePair,
            tiebreak: tb,
        };
    }

    let mut tb = [0u8; 5];
    for (idx, &s) in singles.iter().take(5).enumerate() {
        tb[idx] = s;
    }
    OracleRank {
        category: CoreRank::HighCard,
        tiebreak: tb,
    }
}

#[allow(dead_code)]
pub(crate) fn oracle_from_cards(cards: &[Card]) -> OracleRank {
    let mut set = CardBitSet::new();
    for &c in cards {
        assert!(!set.contains(c), "duplicate card in oracle input: {c}");
        set.insert(c);
    }
    let _ = Suit::suits();
    evaluate_oracle(set)
}
