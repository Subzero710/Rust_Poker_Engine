use std::fmt;
use std::ops::{BitAnd, BitOr};

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlayerBitSet {
    set: u16,
}

impl PlayerBitSet {
    const MAX_PLAYERS: usize = u16::BITS as usize;

    const fn assert_valid_index(idx: usize) {
        assert!(
            idx < Self::MAX_PLAYERS,
            "player index out of bounds for PlayerBitSet"
        );
    }

    #[must_use]
    pub const fn new(players: usize) -> Self {
        assert!(
            players <= Self::MAX_PLAYERS,
            "player count exceeds PlayerBitSet capacity"
        );
        let set = if players == Self::MAX_PLAYERS {
            u16::MAX
        } else {
            (1u16 << players) - 1
        };
        Self { set }
    }

    #[must_use]
    pub const fn count(&self) -> usize {
        self.set.count_ones() as usize
    }

    #[must_use]
    pub const fn empty(&self) -> bool {
        self.set == 0
    }

    pub fn enable(&mut self, idx: usize) {
        Self::assert_valid_index(idx);
        self.set |= 1u16 << idx;
    }

    pub fn disable(&mut self, idx: usize) {
        Self::assert_valid_index(idx);
        self.set &= !(1u16 << idx);
    }

    #[must_use]
    pub const fn get(&self, idx: usize) -> bool {
        Self::assert_valid_index(idx);
        (self.set & (1u16 << idx)) != 0
    }

    #[must_use]
    pub const fn ones(self) -> ActivePlayerBitSetIter {
        ActivePlayerBitSetIter { set: self.set }
    }
}

impl BitOr for PlayerBitSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            set: self.set | rhs.set,
        }
    }
}

impl BitAnd for PlayerBitSet {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self {
            set: self.set & rhs.set,
        }
    }
}

impl fmt::Display for PlayerBitSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for idx in 0..Self::MAX_PLAYERS {
            let marker = if self.get(idx) { "A" } else { "_" };
            f.write_str(marker)?;
        }
        f.write_str("]")
    }
}

impl fmt::Debug for PlayerBitSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PlayerBitSet{self}")
    }
}

#[derive(Debug, Clone)]
pub struct ActivePlayerBitSetIter {
    set: u16,
}

impl Iterator for ActivePlayerBitSetIter {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        if self.set == 0 {
            None
        } else {
            let idx = self.set.trailing_zeros() as usize;
            self.set &= self.set - 1;
            Some(idx)
        }
    }
}
