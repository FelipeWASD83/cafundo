//! Points of the two ways of playing.

use crate::bank::{Question, Tier};
use crate::judge::Hit;

pub const ROUNDS: usize = 7;
pub const MOST: u32 = 700;

/// The most remembered is worth 100 and it falls fast: the tenth is already a poor answer.
const INSIDE_OUT: [u32; 14] = [100, 85, 72, 61, 52, 44, 37, 31, 26, 22, 18, 15, 12, 10];

/// Points of a place in the list, first is 0, with everyone tied in first place worth the same.
pub fn by_place(place: usize, tied: usize) -> u32 {
    if place < tied.max(1) {
        return 100;
    }
    INSIDE_OUT.get(place).copied().unwrap_or(if place < 30 { 6 } else { 3 })
}

pub fn points(q: &Question, hit: &Hit, tier: Tier, inside_out: bool) -> u32 {
    if !inside_out {
        return tier.points();
    }
    match hit {
        Hit::Ranked(i) => by_place(*i, q.tied),
        Hit::Tail(_) | Hit::Word(_) => 1,
        // The player only chose a step, not a place: the middle of it.
        Hit::Own(_) => match tier {
            Tier::Lid => 61,
            Tier::Top | Tier::Trap => 26,
            Tier::Middle => 10,
            Tier::Deep => 6,
            Tier::Bottom => 3,
        },
    }
}

/// The step an inside-out score belongs to, for drawing, sound and words: 4 is the best.
pub fn step(points: u32, inside_out: bool) -> usize {
    if inside_out {
        match points {
            100.. => 4,
            60..100 => 3,
            30..60 => 2,
            10..30 => 1,
            _ => 0,
        }
    } else {
        Tier::from_points(points).map_or(0, Tier::index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_all_the_way() {
        let all: Vec<u32> = (0..40).map(|p| by_place(p, 1)).collect();
        assert!(all.windows(2).all(|w| w[0] >= w[1]));
        assert_eq!((by_place(0, 1), by_place(1, 1), by_place(1, 2), by_place(2, 2)), (100, 85, 100, 72));
    }
}
