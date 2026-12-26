//! A made-up player with weeks behind them, for photos and tests. The game itself never uses it.

use std::sync::atomic::{AtomicBool, Ordering};

use cafundo_core::bank::Tier;
use cafundo_core::day::Day;
use cafundo_core::pick::{self, Luck};
use cafundo_core::save::{Given, Match, Mode, Refused};
use cafundo_core::{score, session};
use game_ui_kit::Input;

use crate::game::Game;

/// Set by the tests of the interface: no picture behind it.
pub static BLIND: AtomicBool = AtomicBool::new(false);

pub const TODAY: (i32, u32, u32) = (2026, 12, 26);

pub fn today() -> Day {
    Day::new(TODAY.0, TODAY.1, TODAY.2)
}

/// Somebody opening the game for the first time.
pub fn fresh() -> Game {
    let mut g = Game::new(None, Input::headless());
    g.world.blind = BLIND.load(Ordering::Relaxed);
    g.world.luck = Luck(5);
    g.world.set_day(today());
    g
}

/// A finished match with answers of every step, the last round empty and with something to dispute.
pub fn finished(g: &Game, mode: Mode, inside_out: bool, seed: u64) -> Match {
    let w = &g.world;
    let mut luck = Luck(seed);
    let ids: Vec<String> = match &mode {
        Mode::Daily(d) | Mode::Archive(d) => w.calendar.questions(*d).unwrap_or_default().to_vec(),
        Mode::Pack(id) => pick::choose(&w.bank, id, inside_out, &[], &Default::default(), &mut luck).into_iter().map(str::to_owned).collect(),
        Mode::Free => pick::choose(&w.bank, "gerais", inside_out, &[], &Default::default(), &mut luck).into_iter().map(str::to_owned).collect(),
        Mode::Endless(id) => {
            let mut out: Vec<String> = vec![];
            while out.len() < 30 {
                let Some(q) = pick::next(&w.bank, id, &out, &[], &Default::default(), &mut luck) else { break };
                out.push(q.to_owned());
            }
            out
        }
    };
    let ids: Vec<&str> = ids.iter().map(String::as_str).filter(|i| w.bank.question(i).is_some()).collect();
    let mut m = session::new_match(&w.bank, mode, inside_out, &ids);
    let steps = [Tier::Middle, Tier::Bottom, Tier::Trap, Tier::Deep, Tier::Lid, Tier::Top];
    let endless = m.is_endless();
    let last = m.rounds.len();
    for (n, r) in m.rounds.iter_mut().enumerate() {
        r.done = true;
        let Some(q) = w.bank.question(&r.question) else { continue };
        if if endless { n % 9 == 7 || n + 2 >= last } else { n + 1 == score::ROUNDS } {
            r.refused.push(Refused { text: "resposta teimosa".into(), why: "“resposta teimosa” não está na lista".into(), accepted: None });
            continue;
        }
        let place = if inside_out {
            [0, 2, 5, 1, 30, 9][n % 6].min(q.answers.len() - 1)
        } else {
            let want = steps[(n + seed as usize) % 6];
            let all: Vec<usize> = (0..q.answers.len()).filter(|i| q.answers[*i].tier == want).collect();
            if all.is_empty() { luck.below(q.answers.len()) } else { all[luck.below(all.len())] }
        };
        let a = &q.answers[place];
        let points = score::points(q, &cafundo_core::judge::Hit::Ranked(place), a.tier, inside_out);
        r.given = Some(Given { name: a.name.clone(), points, tier: a.tier, place: place + 1, of: q.answers.len() });
    }
    m
}

/// Somebody who has played for weeks, with some missed days.
pub fn veteran() -> Game {
    let mut g = fresh();
    let today = today();
    for back in (1..26).rev() {
        let day = Day(today.0 - back);
        if back % 9 == 5 || g.world.calendar.questions(day).is_none() || day < g.world.calendar.start {
            continue;
        }
        g.world.save.arrive(day);
        let m = finished(&g, Mode::Daily(day), false, back as u64);
        g.world.save.finish(&m, day);
        g.world.save.daily.insert(day.to_string(), m);
    }
    g.world.save.arrive(today);
    let packs: Vec<String> = g.world.bank.packs.iter().map(|p| p.info.id.clone()).collect();
    for (n, id) in packs.iter().enumerate() {
        for k in 0..2 {
            let mode = if id == "gerais" { Mode::Free } else { Mode::Pack(id.clone()) };
            let m = finished(&g, mode, k == 1, (n * 7 + k) as u64);
            for r in &m.rounds {
                g.world.save.see(&r.question);
            }
            g.world.save.finish(&m, today);
        }
    }
    for id in ["gerais", "jogos"] {
        let m = finished(&g, Mode::Endless(id.into()), false, 4);
        g.world.save.finish(&m, today);
    }
    g
}

/// The hole with no bottom after some questions, `lamps` still lit.
pub fn endless(id: &str, answered: usize) -> Game {
    let mut g = veteran();
    let mut m = finished(&g, Mode::Endless(id.into()), false, 3);
    m.rounds.truncate(answered + 1);
    if let Some(r) = m.rounds.last_mut() {
        (r.given, r.done) = (None, false);
        r.refused.clear();
    }
    g.world.save.endless = Some(m);
    g.world.play(&mut g.kit, Mode::Endless(id.into()), false);
    g
}

/// Its end, on the page of the result.
pub fn endless_result(id: &str) -> Game {
    let mut g = endless(id, 26);
    while g.world.session.is_some() {
        if let Some(s) = &mut g.world.session {
            s.phase = session::Phase::Reveal;
            let r = &mut s.play.rounds[s.at];
            r.done = true;
            r.refused.push(Refused { text: "resposta teimosa".into(), why: "“resposta teimosa” não está na lista".into(), accepted: None });
        }
        g.world.next(&mut g.kit);
    }
    g
}

/// The page of the end of a match.
pub fn result(mode: Mode, inside_out: bool) -> Game {
    let mut g = veteran();
    let mut m = finished(&g, mode.clone(), inside_out, 3);
    // Only a match already in the shelf opens on its result.
    if let Mode::Daily(d) | Mode::Archive(d) = &mode {
        m.mode = mode.clone();
        g.world.save.daily.insert(d.to_string(), m);
        g.world.play(&mut g.kit, mode, false);
    } else {
        g.world.save.current = Some(m);
        g.world.play(&mut g.kit, mode, inside_out);
    }
    g
}

/// A free match with some questions already answered, so that the scene is deep down.
pub fn halfway(answered: usize) -> Game {
    let mut g = veteran();
    let mut m = finished(&g, Mode::Free, false, 3);
    for r in &mut m.rounds[answered..] {
        (r.given, r.done) = (None, false);
        r.refused.clear();
    }
    g.world.scene.depth = m.points() as f32;
    g.world.session = Some(session::Session::new(m, &g.world.bank, &[], cafundo_core::save::Clock::Normal));
    g.kit.open("play");
    g
}
