//! One match being played: phases, clock and what each Enter means. The screen only asks and draws.

use crate::bank::{Bank, Question, Tier};
use crate::judge::{Hit, Judge, Own, Reason, Verdict};
use crate::save::{Clock, Given, Match, Mode, Refused, Round};
use crate::score;

pub const PREVIEW: f32 = 3.0;
pub const TIME: f32 = 25.0;
/// In the hole with no bottom each question gives half a second less than the one before, down to this.
pub const LEAST_TIME: f32 = 10.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// The question is up and the clock has not started.
    Preview(f32),
    Typing,
    /// "Did you mean...?": the clock waits.
    Asking(Vec<Hit>),
    /// The round is closed; the screen plays the reveal.
    Reveal,
    Over,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Started,
    Accepted { name: String, points: u32, step: usize, trap: bool },
    Refused(String),
    Asked,
    TimeOut,
    Nothing,
}

pub struct Session {
    pub play: Match,
    pub at: usize,
    pub phase: Phase,
    /// Seconds left; infinite with the clock off.
    pub left: f32,
    pub total: f32,
    clock: Clock,
    judge: Option<Judge>,
    asked: String,
}

fn new_round(bank: &Bank, id: &str) -> Round {
    Round { question: id.to_owned(), text: bank.question(id).map_or(String::new(), |q| q.text.clone()), ..Default::default() }
}

pub fn new_match(bank: &Bank, mode: Mode, inside_out: bool, questions: &[&str]) -> Match {
    let rounds = questions.iter().map(|id| new_round(bank, id)).collect();
    Match { mode, inside_out, rounds, out_of_time: false }
}

/// Seconds for a question. The hole with no bottom always has a clock, because time is what puts the lamps out.
fn time(play: &Match, at: usize, clock: Clock) -> f32 {
    let base = if play.is_endless() { (TIME - at as f32 * 0.5).max(LEAST_TIME) } else { TIME };
    match clock {
        _ if matches!(play.mode, Mode::Daily(_)) => TIME,
        Clock::Normal => base,
        Clock::Off if !play.is_endless() => f32::INFINITY,
        Clock::Long | Clock::Off => base * 2.0,
    }
}

impl Session {
    /// Starts a match or goes on with one left in the middle: a question already seen comes back with the time it had.
    pub fn new(play: Match, bank: &Bank, own: &[Own], clock: Clock) -> Session {
        let at = play.rounds.iter().position(|r| !r.done).unwrap_or(play.rounds.len());
        let mut s = Session { play, at, phase: Phase::Over, left: TIME, total: TIME, clock, judge: None, asked: String::new() };
        s.open(bank, own);
        s
    }

    fn open(&mut self, bank: &Bank, own: &[Own]) {
        let Some(r) = self.play.rounds.get(self.at) else {
            self.phase = Phase::Over;
            return;
        };
        self.total = time(&self.play, self.at, self.clock);
        self.judge = bank.question(&r.question).map(|q| Judge::new(q, own));
        // Closing the game does not buy time to think.
        self.left = r.left.map_or(self.total, |l| l.min(self.total));
        self.phase = Phase::Preview(PREVIEW);
    }

    pub fn question<'a>(&self, bank: &'a Bank) -> Option<&'a Question> {
        bank.question(&self.play.rounds.get(self.at.min(self.play.rounds.len().saturating_sub(1)))?.question)
    }

    /// `typed` is what is in the field: when the time ends, it still counts.
    pub fn tick(&mut self, dt: f32, typed: &str, bank: &Bank) -> Event {
        match &mut self.phase {
            Phase::Preview(t) => {
                *t -= dt;
                if *t <= 0.0 {
                    self.phase = Phase::Typing;
                    return Event::Started;
                }
                Event::Nothing
            }
            Phase::Typing => {
                self.left -= dt;
                if self.left.is_finite() {
                    self.play.rounds[self.at].left = Some(self.left.max(0.0));
                }
                if self.left > 0.0 {
                    return Event::Nothing;
                }
                self.left = 0.0;
                match self.submit(typed, bank) {
                    e @ (Event::Accepted { .. } | Event::Asked) => e,
                    _ => {
                        self.close(None);
                        Event::TimeOut
                    }
                }
            }
            _ => Event::Nothing,
        }
    }

    pub fn start_now(&mut self) -> Event {
        if matches!(self.phase, Phase::Preview(_)) {
            self.phase = Phase::Typing;
            return Event::Started;
        }
        Event::Nothing
    }

    pub fn submit(&mut self, typed: &str, bank: &Bank) -> Event {
        if self.phase != Phase::Typing {
            return Event::Nothing;
        }
        let (Some(j), Some(q)) = (&self.judge, self.question(bank)) else { return Event::Nothing };
        match j.judge(typed, bank) {
            Verdict::Accepted(hit) => self.accept(&hit, q),
            Verdict::Unsure(list) => {
                let mut list = list;
                // Alphabetical: the order must not tell which one is worth more.
                list.sort_by_key(|h| crate::text::key(j.name(q, h)));
                self.phase = Phase::Asking(list);
                self.asked = typed.trim().to_owned();
                Event::Asked
            }
            Verdict::Refused(Reason::Empty) => Event::Nothing,
            Verdict::Refused(why) => {
                let shown = typed.trim();
                let why = match why {
                    Reason::Wrong(text) => format!("“{shown}” não vale: {text}"),
                    Reason::OtherThing => format!("“{shown}” já é outra coisa"),
                    _ => format!("“{shown}” não está na lista"),
                };
                self.refuse(shown, &why);
                Event::Refused(why)
            }
        }
    }

    fn refuse(&mut self, text: &str, why: &str) {
        let refused = &mut self.play.rounds[self.at].refused;
        if !refused.iter().any(|r| crate::text::key(&r.text) == crate::text::key(text)) {
            refused.push(Refused { text: text.to_owned(), why: why.to_owned(), accepted: None });
        }
    }

    /// Names offered by "did you mean...?".
    pub fn choices<'a>(&'a self, bank: &'a Bank) -> Vec<&'a str> {
        match (&self.phase, &self.judge, self.question(bank)) {
            (Phase::Asking(list), Some(j), Some(q)) => list.iter().map(|h| j.name(q, h)).collect(),
            _ => vec![],
        }
    }

    /// `None`: none of them.
    pub fn choose(&mut self, which: Option<usize>, bank: &Bank) -> Event {
        let Phase::Asking(list) = &self.phase else { return Event::Nothing };
        match which.and_then(|i| list.get(i).cloned()) {
            Some(hit) => {
                let Some(q) = self.question(bank) else { return Event::Nothing };
                self.accept(&hit, q)
            }
            None => {
                let text = std::mem::take(&mut self.asked);
                let why = format!("“{text}” não está na lista");
                self.refuse(&text, &why);
                if self.left <= 0.0 {
                    self.close(None);
                    return Event::TimeOut;
                }
                self.phase = Phase::Typing;
                Event::Refused(why)
            }
        }
    }

    fn accept(&mut self, hit: &Hit, q: &Question) -> Event {
        let j = self.judge.as_ref().expect("a judge accepted it");
        let tier = j.tier(q, hit);
        let points = score::points(q, hit, tier, self.play.inside_out);
        let place = if let Hit::Ranked(i) = hit { *i + 1 } else { 0 };
        let name = j.name(q, hit).to_owned();
        self.close(Some(Given { name: name.clone(), points, tier, place, of: q.answers.len() }));
        let trap = tier == Tier::Trap && !self.play.inside_out;
        Event::Accepted { name, points, step: score::step(points, self.play.inside_out), trap }
    }

    fn close(&mut self, given: Option<Given>) {
        let r = &mut self.play.rounds[self.at];
        r.given = given;
        r.done = true;
        self.phase = Phase::Reveal;
    }

    /// Length of the fuse of this question next to a whole one.
    pub fn fuse(&self) -> f32 {
        if self.play.is_endless() { self.total / (TIME * if self.clock == Clock::Normal { 1.0 } else { 2.0 }) } else { 1.0 }
    }

    /// One more question for the hole with no bottom, before `next`.
    pub fn add(&mut self, bank: &Bank, question: &str) {
        self.play.rounds.push(new_round(bank, question));
    }

    /// After the reveal: next question or the end.
    pub fn next(&mut self, bank: &Bank, own: &[Own]) {
        if self.phase == Phase::Reveal {
            self.at += 1;
            self.open(bank, own);
        }
    }

    /// Share of the time still there, 1 with the clock off.
    pub fn fraction(&self) -> f32 {
        if self.total.is_finite() { (self.left / self.total).clamp(0.0, 1.0) } else { 1.0 }
    }
}

/// Short text for the clipboard: mode, points and one mark per question, with no answer in it.
pub fn share(m: &Match, title: &str, streak: u32) -> String {
    if m.is_endless() {
        let count = |least: u32| m.rounds.iter().filter(|r| r.points() == least).count();
        return format!("Cafundó · {title}\n{} pontos em {} perguntas\n💎 {}  🟩 {}  🟨 {}", m.points(), m.rounds.len(), count(100), count(85), count(60));
    }
    let marks: String = m
        .rounds
        .iter()
        .map(|r| {
            let Some(g) = &r.given else { return '⬛' };
            if g.tier == Tier::Trap && !m.inside_out {
                return '🍬';
            }
            ['🟫', '🟧', '🟨', '🟩', '💎'][score::step(g.points, m.inside_out)]
        })
        .collect();
    let mut out = format!("Cafundó · {title}\n{} de {} {marks}", m.points(), score::MOST);
    if streak > 1 {
        out.push_str(&format!("\n{streak} dias seguidos"));
    }
    out
}
