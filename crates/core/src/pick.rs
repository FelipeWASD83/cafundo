//! Choosing the questions of a match that is not the daily one.

use std::collections::HashSet;

use crate::bank::{Bank, GENERAL, Question};
use crate::day::{Calendar, Day};
use crate::score::ROUNDS;

/// Small and repeatable: the tests and the simulator need the same luck twice.
#[derive(Clone, Debug)]
pub struct Luck(pub u64);

impl Luck {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

/// Days ahead whose daily questions no other mode may show.
pub const GUARDED_DAYS: i32 = 21;

pub fn guarded(calendar: &Calendar, today: Day) -> HashSet<&str> {
    (0..GUARDED_DAYS).filter_map(|n| calendar.questions(Day(today.0 + n))).flatten().map(String::as_str).collect()
}

/// The next question of a hole with no bottom: easy ones to begin with, no theme again so soon, the ones seen longest ago first.
/// Nothing comes back in the same match before the pack is over.
pub fn next<'a>(bank: &'a Bank, pack: &str, played: &[String], seen: &[String], guarded: &HashSet<&str>, luck: &mut Luck) -> Option<&'a str> {
    let pack = bank.pack(pack)?;
    let general = pack.info.id == GENERAL;
    let mut pool: Vec<&Question> = pack.questions.iter().filter(|q| !general || !guarded.contains(q.id.as_str())).collect();
    luck.shuffle(&mut pool);
    let last = |list: &[String], q: &Question| list.iter().rposition(|s| *s == q.id).map_or(0, |at| at + 1);
    pool.sort_by_key(|q| (last(played, q), last(seen, q)));
    let recent: Vec<&str> = played.iter().rev().take(3).filter_map(|id| bank.question(id)).map(|q| q.theme.as_str()).collect();
    let easy = played.len() < 3;
    let fits = |q: &&&Question, strict: bool| (!strict || !easy || q.level == 1) && !recent.contains(&q.theme.as_str()) && !played.contains(&q.id);
    let found = pool.iter().find(|q| fits(q, true)).or_else(|| pool.iter().find(|q| fits(q, false)));
    found.or(pool.first()).map(|q| q.id.as_str())
}

/// Seven questions of a pack: never seen ones first, then the ones seen longest ago, with mixed themes and levels.
/// `seen` goes from the oldest to the newest.
pub fn choose<'a>(bank: &'a Bank, pack: &str, inside_out: bool, seen: &[String], guarded: &HashSet<&str>, luck: &mut Luck) -> Vec<&'a str> {
    let Some(pack) = bank.pack(pack) else { return vec![] };
    let mut pool: Vec<&Question> = pack.questions.iter().filter(|q| !inside_out || q.reverse).collect();
    if pack.info.id == GENERAL {
        let free: Vec<&Question> = pool.iter().copied().filter(|q| !guarded.contains(q.id.as_str())).collect();
        if free.len() >= ROUNDS {
            pool = free;
        }
    }
    luck.shuffle(&mut pool);
    // How long ago: 0 is never. The newest third of the pool only comes back when there is nothing else.
    let age = |q: &Question| seen.iter().rposition(|s| *s == q.id).map_or(0, |at| at + 1);
    pool.sort_by_key(|q| age(q));
    let mut out: Vec<&Question> = vec![];
    for strict in [2, 1, 0] {
        for q in &pool {
            if out.len() == ROUNDS {
                break;
            }
            let same_theme = out.iter().filter(|o| o.theme == q.theme).count();
            let same_level = out.iter().filter(|o| o.level == q.level).count();
            let fits = match strict {
                2 => same_theme == 0 && same_level < 3,
                1 => same_theme < 3 && same_level < 5,
                _ => true,
            };
            if fits && !out.iter().any(|o| o.id == q.id) {
                out.push(q);
            }
        }
    }
    // Opens easy: nobody starts a match with a blank.
    out.sort_by_key(|q| q.level);
    let first = out.first().copied();
    let mut rest: Vec<&Question> = out.into_iter().skip(1).collect();
    luck.shuffle(&mut rest);
    first.into_iter().chain(rest).map(|q| q.id.as_str()).collect()
}
