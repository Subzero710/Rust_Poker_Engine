use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const NUM_SUITS: usize = 4;
const NUM_VALUES: usize = 13;
const TOTAL_CARDS: usize = NUM_SUITS * NUM_VALUES;
const MAX_CARDS: usize = 7;

const CATEGORY_SHIFT: u16 = 12;
const VALUE_MASK: u16 = (1 << CATEGORY_SHIFT) - 1;

const CAT_HIGH_CARD: u16 = 0;
const CAT_ONE_PAIR: u16 = 1;
const CAT_TWO_PAIR: u16 = 2;
const CAT_THREE_OF_A_KIND: u16 = 3;
const CAT_STRAIGHT: u16 = 4;
const CAT_FLUSH: u16 = 5;
const CAT_FULL_HOUSE: u16 = 6;
const CAT_FOUR_OF_A_KIND: u16 = 7;
const CAT_STRAIGHT_FLUSH: u16 = 8;

/// Multiplicateurs additifs sans collision à nombre de cartes fixé (c[i] <= 4, somme <= 7).
/// Le bit 24 encode le nombre de cartes pour éviter toute collision entre tailles différentes.
const COUNT_BIT: u32 = 1 << 24;
const RANK_KEYS: [u32; NUM_VALUES] = [
    COUNT_BIT,
    COUNT_BIT + 1,
    COUNT_BIT + 5,
    COUNT_BIT + 22,
    COUNT_BIT + 98,
    COUNT_BIT + 453,
    COUNT_BIT + 2031,
    COUNT_BIT + 8698,
    COUNT_BIT + 22854,
    COUNT_BIT + 83661,
    COUNT_BIT + 262349,
    COUNT_BIT + 636345,
    COUNT_BIT + 1479181,
];

/// Décalage des 4 compteurs de couleur biaisés (biais = 3, seuil flush = 3 + 5 = 8 = 0b1000).
const SUIT_SHIFT: u32 = 48;
const RANK_KEY_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;
const DEFAULT_KEY: u64 = 0x3333_0000_0000_0000;
const FLUSH_CHECK_MASK: u64 = 0x8888_0000_0000_0000;

/// Paramètres du hachage parfait par déplacement de lignes (row displacement).
const PERF_HASH_SHIFT: usize = 12;
const PERF_HASH_COL_MASK: usize = (1 << PERF_HASH_SHIFT) - 1;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Strength {
    category: u16,
    tiebreak: [u8; 5],
}

fn find_straight_high(mask: u16) -> Option<u8> {
    // Quintes de A-high (12) down to 6-high (4)
    for high in (4..=12).rev() {
        let straight_mask = 0x1Fu16 << (high - 4);
        if (mask & straight_mask) == straight_mask {
            return Some(high);
        }
    }
    // Quinte roue A-2-3-4-5 -> high = 3 (Five)
    let wheel_mask = (1u16 << 12) | 0b1111u16;
    if (mask & wheel_mask) == wheel_mask {
        return Some(3);
    }
    None
}

fn classify_histogram(counts: &[u8; NUM_VALUES]) -> Strength {
    let mut present_mask = 0u16;
    let mut quads = Vec::new();
    let mut trips = Vec::new();
    let mut pairs = Vec::new();
    let mut singles = Vec::new();

    for (val, &c) in counts.iter().enumerate().rev() {
        if c > 0 {
            present_mask |= 1u16 << val;
        }
        match c {
            4 => quads.push(val as u8 + 1),
            3 => trips.push(val as u8 + 1),
            2 => pairs.push(val as u8 + 1),
            1 => singles.push(val as u8 + 1),
            0 => {}
            _ => panic!("invalid card count per value: {c}"),
        }
    }

    if let Some(&q) = quads.first() {
        let mut kicker = 0u8;
        for v in (0..NUM_VALUES).rev() {
            if counts[v] > 0 && (v as u8 + 1) != q {
                kicker = v as u8 + 1;
                break;
            }
        }
        return Strength {
            category: CAT_FOUR_OF_A_KIND,
            tiebreak: [q, kicker, 0, 0, 0],
        };
    }

    if let Some(&t) = trips.first() {
        let second_pair = if trips.len() >= 2 {
            Some(trips[1])
        } else {
            pairs.first().copied()
        };
        if let Some(p) = second_pair {
            return Strength {
                category: CAT_FULL_HOUSE,
                tiebreak: [t, p, 0, 0, 0],
            };
        }
    }

    if let Some(high) = find_straight_high(present_mask) {
        return Strength {
            category: CAT_STRAIGHT,
            tiebreak: [high + 1, 0, 0, 0, 0],
        };
    }

    if let Some(&t) = trips.first() {
        let mut tb = [t, 0, 0, 0, 0];
        for (idx, &s) in (1..).zip(singles.iter()).take(2) {
            tb[idx] = s;
        }
        return Strength {
            category: CAT_THREE_OF_A_KIND,
            tiebreak: tb,
        };
    }

    if pairs.len() >= 2 {
        let p1 = pairs[0];
        let p2 = pairs[1];
        let mut kicker = 0u8;
        for v in (0..NUM_VALUES).rev() {
            let rv = v as u8 + 1;
            if counts[v] > 0 && rv != p1 && rv != p2 {
                kicker = rv;
                break;
            }
        }
        return Strength {
            category: CAT_TWO_PAIR,
            tiebreak: [p1, p2, kicker, 0, 0],
        };
    }

    if let Some(&p) = pairs.first() {
        let mut tb = [p, 0, 0, 0, 0];
        for (idx, &s) in (1..).zip(singles.iter()).take(3) {
            tb[idx] = s;
        }
        return Strength {
            category: CAT_ONE_PAIR,
            tiebreak: tb,
        };
    }

    let mut tb = [0u8; 5];
    for (idx, &s) in singles.iter().take(5).enumerate() {
        tb[idx] = s;
    }
    Strength {
        category: CAT_HIGH_CARD,
        tiebreak: tb,
    }
}

fn classify_flush_mask(mask: u16) -> Strength {
    if let Some(high) = find_straight_high(mask) {
        return Strength {
            category: CAT_STRAIGHT_FLUSH,
            tiebreak: [high + 1, 0, 0, 0, 0],
        };
    }

    let mut tb = [0u8; 5];
    let mut idx = 0;
    for v in (0..NUM_VALUES).rev() {
        if (mask & (1u16 << v)) != 0 {
            tb[idx] = v as u8 + 1;
            idx += 1;
            if idx == 5 {
                break;
            }
        }
    }
    Strength {
        category: CAT_FLUSH,
        tiebreak: tb,
    }
}

fn enumerate_histograms(
    idx: usize,
    remaining: usize,
    current: &mut [u8; NUM_VALUES],
    out: &mut Vec<([u8; NUM_VALUES], usize)>,
) {
    let used = MAX_CARDS - remaining;
    if idx == NUM_VALUES {
        out.push((*current, used));
        return;
    }
    let max_here = remaining.min(4);
    for c in 0..=max_here {
        current[idx] = c as u8;
        enumerate_histograms(idx + 1, remaining - c, current, out);
    }
    current[idx] = 0;
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let mut histograms = Vec::new();
    let mut current = [0u8; NUM_VALUES];
    enumerate_histograms(0, MAX_CARDS, &mut current, &mut histograms);

    let mut key_to_strength = BTreeMap::<u32, Strength>::new();
    let mut category_strengths: [BTreeSet<[u8; 5]>; 9] = std::array::from_fn(|_| BTreeSet::new());
    let mut five_card_classes: [BTreeSet<[u8; 5]>; 9] = std::array::from_fn(|_| BTreeSet::new());

    for (hist, card_count) in &histograms {
        let mut key = 0u32;
        for (v, &c) in hist.iter().enumerate() {
            key += (c as u32) * RANK_KEYS[v];
        }
        let strength = classify_histogram(hist);
        assert!(
            key_to_strength.insert(key, strength).is_none(),
            "rank key collision detected at key {key}"
        );
        category_strengths[strength.category as usize].insert(strength.tiebreak);
        if *card_count == 5 {
            five_card_classes[strength.category as usize].insert(strength.tiebreak);
        }
    }

    let mut flush_mask_strengths = vec![None; 1 << NUM_VALUES];
    for mask in 0u16..(1u16 << NUM_VALUES) {
        if mask.count_ones() >= 5 {
            let strength = classify_flush_mask(mask);
            flush_mask_strengths[mask as usize] = Some(strength);
            category_strengths[strength.category as usize].insert(strength.tiebreak);
            if mask.count_ones() == 5 {
                five_card_classes[strength.category as usize].insert(strength.tiebreak);
            }
        }
    }

    // Validation des 7 462 classes d'équivalence à 5 cartes
    let expected_five_card_counts = [1277usize, 2860, 858, 858, 10, 1277, 156, 156, 10];
    let mut total_five_card = 0usize;
    for cat in 0..9 {
        let actual = five_card_classes[cat].len();
        assert_eq!(
            actual, expected_five_card_counts[cat],
            "unexpected 5-card class count for category {cat}"
        );
        total_five_card += actual;
    }
    assert_eq!(total_five_card, 7462, "total 5-card classes must be 7462");

    // Attribution des sous-rangs par catégorie
    let mut subrank_maps: [BTreeMap<[u8; 5], u16>; 9] = std::array::from_fn(|_| BTreeMap::new());
    let mut cat_five_min = [0u16; 9];
    let mut cat_five_max = [0u16; 9];

    for cat in 0..9 {
        for (next_sub, &tb) in (1u16..).zip(category_strengths[cat].iter()) {
            assert!(next_sub <= VALUE_MASK, "subrank overflow in category {cat}");
            let packed = ((cat as u16) << CATEGORY_SHIFT) | next_sub;
            subrank_maps[cat].insert(tb, packed);
            if five_card_classes[cat].contains(&tb) {
                if cat_five_min[cat] == 0 {
                    cat_five_min[cat] = packed;
                }
                cat_five_max[cat] = packed;
            }
        }
    }

    assert_eq!(
        subrank_maps[CAT_STRAIGHT_FLUSH as usize].len(),
        10,
        "must have exactly 10 straight flush subranks"
    );

    // Validation des bornes et de la disjonction des plages par catégorie
    for cat in 0..9 {
        let floor = (cat as u16) << CATEGORY_SHIFT;
        let next_floor = ((cat + 1) as u16) << CATEGORY_SHIFT;
        assert!(
            cat_five_min[cat] > floor && cat_five_min[cat] < next_floor,
            "invalid minimum rank boundary for category {cat}"
        );
        assert!(
            cat_five_max[cat] >= cat_five_min[cat] && cat_five_max[cat] < next_floor,
            "invalid maximum rank boundary for category {cat}"
        );
        if cat > 0 {
            assert!(
                cat_five_max[cat - 1] < cat_five_min[cat],
                "overlapping category rank ranges at category {cat}"
            );
        }
    }
    assert_eq!(
        cat_five_max[CAT_STRAIGHT_FLUSH as usize],
        (CAT_STRAIGHT_FLUSH << CATEGORY_SHIFT) | 10,
        "royal flush must be StraightFlush(10)"
    );

    // Construction de FLUSH_LOOKUP
    let mut flush_lookup = vec![0u16; 1 << NUM_VALUES];
    for mask in 0usize..(1 << NUM_VALUES) {
        if let Some(strength) = flush_mask_strengths[mask] {
            flush_lookup[mask] = subrank_maps[strength.category as usize][&strength.tiebreak];
        }
    }

    // Construction de la table par déplacement de lignes (first-fit decreasing)
    let max_key = *key_to_strength.keys().next_back().expect("non-empty keys") as usize;
    let num_rows = (max_key >> PERF_HASH_SHIFT) + 1;
    let mut rows: Vec<(usize, Vec<(usize, u16)>)> =
        (0..num_rows).map(|r| (r, Vec::new())).collect();

    for (&key, strength) in &key_to_strength {
        let packed = subrank_maps[strength.category as usize][&strength.tiebreak];
        let row = (key as usize) >> PERF_HASH_SHIFT;
        let col = (key as usize) & PERF_HASH_COL_MASK;
        rows[row].1.push((col, packed));
    }

    rows.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));

    let mut row_offsets = vec![0u32; num_rows];
    let mut lookup: Vec<u16> = Vec::new();
    let mut occupied: Vec<bool> = Vec::new();

    for (row_idx, entries) in rows {
        if entries.is_empty() {
            continue;
        }
        let max_col = entries.iter().map(|&(c, _)| c).max().unwrap_or(0);
        let mut offset = 0usize;
        loop {
            let needed = offset + max_col + 1;
            if needed > occupied.len() {
                occupied.resize(needed, false);
                lookup.resize(needed, 0);
            }
            let fits = entries.iter().all(|&(c, _)| !occupied[offset + c]);
            if fits {
                for &(c, packed) in &entries {
                    occupied[offset + c] = true;
                    lookup[offset + c] = packed;
                }
                row_offsets[row_idx] = offset as u32;
                break;
            }
            offset += 1;
        }
    }

    // Relecture de validation pour toutes les clés atteignables
    for (&key, strength) in &key_to_strength {
        let expected = subrank_maps[strength.category as usize][&strength.tiebreak];
        let r = (key as usize) >> PERF_HASH_SHIFT;
        let c = (key as usize) & PERF_HASH_COL_MASK;
        let pos = row_offsets[r] as usize + c;
        assert_eq!(lookup[pos], expected, "lookup readback mismatch at {key}");
    }

    // Contributions des cartes
    let mut cards_key = [0u64; TOTAL_CARDS];
    let mut cards_mask = [0u64; TOTAL_CARDS];
    for suit in 0..NUM_SUITS {
        for (value, &rk) in RANK_KEYS.iter().enumerate() {
            let idx = suit * NUM_VALUES + value;
            let suit_bit = 1u64 << (SUIT_SHIFT + (suit as u32) * 4);
            cards_key[idx] = suit_bit + u64::from(rk);
            cards_mask[idx] = 1u64 << idx;
            assert!(cards_mask[idx].count_ones() == 1);
            assert_eq!(cards_key[idx] & RANK_KEY_MASK, u64::from(rk));
            assert_eq!(cards_key[idx] & !RANK_KEY_MASK, suit_bit);
        }
    }

    let mut code = String::new();
    let _ = writeln!(
        code,
        "pub(crate) const DEFAULT_KEY: u64 = {DEFAULT_KEY:#018x};"
    );
    let _ = writeln!(
        code,
        "pub(crate) const FLUSH_CHECK_MASK: u64 = {FLUSH_CHECK_MASK:#018x};"
    );
    let _ = writeln!(code, "pub(crate) const SUIT_SHIFT: u32 = {SUIT_SHIFT};");
    let _ = writeln!(
        code,
        "pub(crate) const PERF_HASH_SHIFT: usize = {PERF_HASH_SHIFT};"
    );
    let _ = writeln!(
        code,
        "pub(crate) const PERF_HASH_COL_MASK: usize = {PERF_HASH_COL_MASK};"
    );
    let _ = writeln!(
        code,
        "pub(crate) const RANK_FIVE_CARD_MIN: u16 = {};",
        cat_five_min[0]
    );
    let _ = writeln!(
        code,
        "pub(crate) const RANK_MAX: u16 = {};",
        cat_five_max[8]
    );
    let _ = writeln!(
        code,
        "pub(crate) const CATEGORY_FIVE_MIN: [u16; 9] = {cat_five_min:?};"
    );
    let _ = writeln!(
        code,
        "pub(crate) const CATEGORY_FIVE_MAX: [u16; 9] = {cat_five_max:?};"
    );

    let _ = write!(code, "pub(crate) const CARDS_KEY: [u64; {TOTAL_CARDS}] = [");
    for v in cards_key {
        let _ = write!(code, "{v}, ");
    }
    let _ = writeln!(code, "];");

    let _ = write!(
        code,
        "pub(crate) const CARDS_MASK: [u64; {TOTAL_CARDS}] = ["
    );
    for v in cards_mask {
        let _ = write!(code, "{v:#x}, ");
    }
    let _ = writeln!(code, "];");

    let _ = write!(
        code,
        "pub(crate) static ROW_OFFSETS: [u32; {}] = [",
        row_offsets.len()
    );
    for v in row_offsets {
        let _ = write!(code, "{v}, ");
    }
    let _ = writeln!(code, "];");

    let _ = write!(
        code,
        "pub(crate) static LOOKUP: [u16; {}] = [",
        lookup.len()
    );
    for v in lookup {
        let _ = write!(code, "{v}, ");
    }
    let _ = writeln!(code, "];");

    let _ = write!(
        code,
        "pub(crate) static FLUSH_LOOKUP: [u16; {}] = [",
        flush_lookup.len()
    );
    for v in flush_lookup {
        let _ = write!(code, "{v}, ");
    }
    let _ = writeln!(code, "];");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR must be set by Cargo");
    let dest = Path::new(&out_dir).join("eval_tables.rs");
    fs::write(dest, code).expect("failed to write eval_tables.rs");
}
