//! The player's progress: one file, written whole or not at all, with copies of the last ones.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::bank::Tier;
use crate::day::Day;
use crate::judge::Own;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Daily(Day),
    /// A day that was missed: does not count for the streak.
    Archive(Day),
    Free,
    Pack(String),
    /// A hole with no bottom, with the questions of one pack: it only ends when the lamps go out.
    Endless(String),
}

impl Mode {
    /// Name of the record book this mode writes in.
    pub fn book(&self, inside_out: bool) -> String {
        let name = match self {
            Mode::Daily(_) => "diario".into(),
            Mode::Archive(_) => "arquivo".into(),
            Mode::Free => "livre".into(),
            Mode::Pack(id) => format!("pacote:{id}"),
            Mode::Endless(id) => format!("infinito:{id}"),
        };
        if inside_out { format!("{name}:avesso") } else { name }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Given {
    pub name: String,
    pub points: u32,
    pub tier: Tier,
    /// Place in the list, first is 1. Zero for what has no place.
    pub place: usize,
    /// How many ranked answers there were.
    pub of: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refused {
    pub text: String,
    pub why: String,
    #[serde(default)]
    pub accepted: Option<Tier>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub question: String,
    /// Kept so that an old day still reads well if the question changes in a new version.
    pub text: String,
    pub given: Option<Given>,
    #[serde(default)]
    pub refused: Vec<Refused>,
    /// Seconds left, for a match interrupted in the middle. `None`: not shown yet.
    #[serde(default)]
    pub left: Option<f32>,
    pub done: bool,
}

impl Round {
    pub fn points(&self) -> u32 {
        self.given.as_ref().map_or(0, |g| g.points)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Match {
    pub mode: Mode,
    pub inside_out: bool,
    pub rounds: Vec<Round>,
    /// The PC clock went back after this day was played: it stays played, but out of the streak.
    #[serde(default)]
    pub out_of_time: bool,
}

impl Match {
    pub fn points(&self) -> u32 {
        self.rounds.iter().map(Round::points).sum()
    }

    pub fn is_endless(&self) -> bool {
        matches!(self.mode, Mode::Endless(_))
    }

    pub fn done(&self) -> bool {
        self.rounds.iter().all(|r| r.done) && (!self.is_endless() || self.lamps() == 0)
    }

    /// Lamps still burning in the hole with no bottom: a round with no answer puts one out, a relic lights one again.
    pub fn lamps(&self) -> u32 {
        self.lamps_after(self.rounds.len())
    }

    /// The same, counting only the first rounds.
    pub fn lamps_after(&self, rounds: usize) -> u32 {
        self.rounds.iter().take(rounds).filter(|r| r.done).fold(LAMPS, |left, r| match &r.given {
            _ if left == 0 => 0,
            None => left - 1,
            Some(g) if g.points >= 100 => (left + 1).min(LAMPS),
            Some(_) => left,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub matches: u32,
    pub sum: u64,
    pub best: u32,
}

impl Book {
    pub fn mean(&self) -> u32 {
        if self.matches == 0 { 0 } else { (self.sum as f64 / f64::from(self.matches)).round() as u32 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rare {
    pub name: String,
    pub question: String,
    pub text: String,
    pub points: u32,
    pub place: usize,
    pub of: usize,
    pub day: Day,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clock {
    #[default]
    Normal,
    /// Twice the time.
    Long,
    Off,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub master: f32,
    pub music: f32,
    pub effects: f32,
    pub fullscreen: bool,
    pub scale: f32,
    /// Only outside the daily game.
    pub clock: Clock,
    pub calm: bool,
    pub inside_out: bool,
    pub limit: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { master: 0.8, music: 0.5, effects: 0.8, fullscreen: true, scale: 1.0, clock: Clock::Normal, calm: false, inside_out: false, limit: 1 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub version: u32,
    pub options: Options,
    pub daily: BTreeMap<String, Match>,
    pub books: BTreeMap<String, Book>,
    /// Questions already shown in any mode, oldest first, each one once.
    pub seen: Vec<String>,
    pub rare: Vec<Rare>,
    pub own: Vec<Own>,
    /// Match outside the daily game left in the middle.
    pub current: Option<Match>,
    /// The same for the hole with no bottom. Apart, so that one never costs the other.
    pub endless: Option<Match>,
    pub last_day: Option<Day>,
    /// Lines of Bolota already said, so that they take long to come back.
    pub said: Vec<String>,
    pub tips: BTreeSet<String>,
}

pub const LAMPS: u32 = 3;
pub const RARE_KEPT: usize = 40;

impl Save {
    /// The date moved. Going back never gives a second try nor keeps a streak made in the future.
    pub fn arrive(&mut self, today: Day) -> bool {
        let back = self.last_day.is_some_and(|d| d > today);
        if back {
            for m in self.daily.values_mut() {
                if matches!(m.mode, Mode::Daily(d) if d > today) {
                    m.out_of_time = true;
                }
            }
        }
        self.last_day = Some(today);
        back
    }

    fn counts(&self, day: Day) -> bool {
        self.daily.get(&day.to_string()).is_some_and(|m| m.done() && !m.out_of_time && matches!(m.mode, Mode::Daily(_)))
    }

    /// Days in a row up to today; today still open does not break it.
    pub fn streak(&self, today: Day) -> u32 {
        let mut day = if self.counts(today) { today } else { Day(today.0 - 1) };
        let mut n = 0;
        while self.counts(day) {
            n += 1;
            day.0 -= 1;
        }
        n
    }

    pub fn best_streak(&self) -> u32 {
        let (mut best, mut run, mut last) = (0, 0, None);
        for k in self.daily.keys() {
            let Some(day) = Day::parse(k).filter(|d| self.counts(*d)) else { continue };
            run = if last == Some(Day(day.0 - 1)) { run + 1 } else { 1 };
            last = Some(day);
            best = best.max(run);
        }
        best
    }

    pub fn see(&mut self, question: &str) {
        self.seen.retain(|s| s != question);
        self.seen.push(question.to_owned());
    }

    /// Writes a finished match in the books. Once per match.
    pub fn finish(&mut self, m: &Match, today: Day) {
        let book = self.books.entry(m.mode.book(m.inside_out)).or_default();
        book.matches += 1;
        book.sum += u64::from(m.points());
        book.best = book.best.max(m.points());
        if !m.inside_out {
            for r in &m.rounds {
                self.remember_rare(r, today);
            }
        }
    }

    fn remember_rare(&mut self, r: &Round, day: Day) {
        let Some(g) = &r.given else { return };
        if g.points < 60 || self.rare.iter().any(|x| x.question == r.question && x.name == g.name) {
            return;
        }
        self.rare.push(Rare { name: g.name.clone(), question: r.question.clone(), text: r.text.clone(), points: g.points, place: g.place, of: g.of, day });
        self.rare.sort_by(|a, b| {
            let far = |r: &Rare| if r.of == 0 { 0.0 } else { r.place as f32 / r.of as f32 };
            b.points.cmp(&a.points).then(far(b).total_cmp(&far(a)))
        });
        self.rare.truncate(RARE_KEPT);
    }

    /// The player says a refused answer was right. It is worth the chosen step from now on, and this match is corrected.
    /// If the round already had a better answer, the better one stays.
    pub fn accept(&mut self, m: &mut Match, round: usize, refused: usize, tier: Tier, points: u32, today: Day) {
        let before = m.points();
        let r = &mut m.rounds[round];
        let name = r.refused[refused].text.trim().to_owned();
        r.refused[refused].accepted = Some(tier);
        if !self.own.iter().any(|o| o.question == r.question && o.name == name) {
            self.own.push(Own { question: r.question.clone(), name: name.clone(), tier });
        }
        if r.points() < points {
            r.given = Some(Given { name, points, tier, place: 0, of: 0 });
        }
        let after = m.points();
        if let Some(book) = self.books.get_mut(&m.mode.book(m.inside_out)) {
            book.sum += u64::from(after - before);
            book.best = book.best.max(after);
        }
        if !m.inside_out {
            let r = m.rounds[round].clone();
            self.remember_rare(&r, today);
        }
        if let Mode::Daily(d) | Mode::Archive(d) = &m.mode {
            self.daily.insert(d.to_string(), m.clone());
        }
    }
}

const COPIES: usize = 5;

/// Where the progress lives on disk.
pub struct Shelf {
    folder: PathBuf,
}

impl Shelf {
    pub fn new(folder: &Path) -> Shelf {
        Shelf { folder: folder.to_owned() }
    }

    fn file(&self) -> PathBuf {
        self.folder.join("progresso.json")
    }

    fn copy(&self, n: usize) -> PathBuf {
        self.folder.join("copias").join(format!("progresso-{n}.json"))
    }

    /// The newest file that opens. The second value tells that the main one was broken and a copy took its place.
    pub fn load(&self) -> (Save, bool) {
        let read = |p: &Path| std::fs::read(p).ok().and_then(|b| serde_json::from_slice::<Save>(&b).ok());
        if let Some(s) = read(&self.file()) {
            return (s, false);
        }
        let broken = self.file().exists();
        if broken {
            // Never thrown away: it may still be saved by hand.
            let _ = std::fs::copy(self.file(), self.folder.join("progresso-quebrado.json"));
        }
        match (1..=COPIES).find_map(|n| read(&self.copy(n))) {
            Some(s) => (s, true),
            None => (Save::default(), broken),
        }
    }

    pub fn write(&self, save: &Save) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        let new = self.folder.join("progresso.tmp");
        let file = std::fs::File::create(&new)?;
        serde_json::to_writer(std::io::BufWriter::new(&file), save)?;
        file.sync_all()?;
        std::fs::rename(new, self.file())
    }

    /// Pushes the copies one step back and puts the present file first. Called when the game opens and when a match ends.
    pub fn back_up(&self) -> std::io::Result<()> {
        if !self.file().exists() {
            return Ok(());
        }
        std::fs::create_dir_all(self.folder.join("copias"))?;
        for n in (1..COPIES).rev() {
            if self.copy(n).exists() {
                std::fs::rename(self.copy(n), self.copy(n + 1))?;
            }
        }
        std::fs::copy(self.file(), self.copy(1)).map(|_| ())
    }
}
