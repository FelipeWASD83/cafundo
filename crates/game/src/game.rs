//! State of the program: what is saved, the match being played and what the screens asked for.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::sync::mpsc::{Receiver, channel};

use cafundo_core::bank::{Bank, GENERAL, Tier};
use cafundo_core::day::{Calendar, Day};
use cafundo_core::judge::Hit;
use cafundo_core::pick::{self, Luck};
use cafundo_core::save::{Match, Mode, Save, Shelf};
use cafundo_core::score;
use cafundo_core::session::{self, Event, Phase, Session};
use egui::Color32;
use game_ui_kit::{Input, Kit, Texts, ToastKind};

use crate::art::{Art, Atlas};
use crate::field::Field;
use crate::scene::{Beat, Face, Scene};
use crate::sound::Fx;
use crate::ui;
use crate::update;

/// Frames per second allowed by the option `limit`; zero follows the screen.
pub const LIMITS: [f64; 3] = [60.0, 0.0, f64::INFINITY];
const CREAM: Color32 = Color32::from_rgb(255, 244, 220);

#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Idle,
    Checking,
    None,
    Found(update::Release),
    Installing,
    Failed(update::Error),
}

pub enum Answer {
    Checked(Result<Option<update::Release>, update::Error>),
    Installed(Result<(), update::Error>),
}

/// What Bolota says, and how long ago.
#[derive(Clone, Debug, Default)]
pub struct Say {
    pub text: String,
    pub age: f32,
}

/// The finished match on the screen of the result.
pub struct Finished {
    pub play: Match,
    pub record: Option<u32>,
    pub row: usize,
}

pub struct World {
    pub bank: Arc<Bank>,
    pub calendar: Calendar,
    pub save: Save,
    shelf: Option<Shelf>,
    pub today: Day,
    fixed_day: bool,
    pub art: Arc<Art>,
    pub atlas: Option<Atlas>,
    pub picture: Option<egui::TextureHandle>,
    canvas: egui::ColorImage,
    pub scene: Scene,
    pub session: Option<Session>,
    pub field: Field,
    pub finished: Option<Finished>,
    pub sounds: Vec<Fx>,
    pub say: Say,
    /// Why the last answer was refused, and how long ago.
    pub refused: Option<(String, f32)>,
    /// Seconds since Bolota stopped, while the reveal is on the screen.
    pub landed: Option<f32>,
    pub missed: bool,
    lines: HashMap<String, Vec<String>>,
    pub luck: Luck,
    pub pack: String,
    pub month: (i32, u32),
    /// Refused answer being accepted: round and place in its list.
    pub dispute: Option<(usize, usize)>,
    /// Match that waits for the answer about the one left in the middle.
    wanted: Option<(Mode, bool)>,
    pub tab: usize,
    pub finds_tab: usize,
    pub news: News,
    answers: Option<Receiver<Answer>>,
    pub data: Option<PathBuf>,
    pub quit: bool,
    tick: i32,
    clock: f32,
    pub toasts: Vec<(String, ToastKind)>,
    pub problem: Option<String>,
    /// Leaves the picture out, for the tests that only look at the interface.
    pub blind: bool,
}

pub struct Game {
    pub kit: Kit,
    pub world: World,
}

/// Folder of the questions: beside the program, or above it, in the project, while it is being made.
pub fn data_folder() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let found = || exe.ancestors().skip(1).map(|p| p.join("data")).find(|p| p.join(GENERAL).is_dir());
    std::env::var_os("CAFUNDO_DATA").map(PathBuf::from).or_else(found).unwrap_or_else(|| "data".into())
}

pub fn local_day() -> Day {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    Day::new(t.wYear.into(), t.wMonth.into(), t.wDay.into())
}

fn table(source: &str) -> impl Iterator<Item = (&str, &str)> {
    source.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(k, v)| (k.trim(), v.trim()))
}

impl Game {
    /// `progress` is where the save lives, `None` for tests and photos.
    pub fn new(progress: Option<&Path>, input: Input) -> Game {
        let data = data_folder();
        let texts = std::fs::read_to_string(data.join("textos.txt")).unwrap_or_default();
        // The kit wants two languages and this game has one: the questions are about Portuguese.
        let texts: String = table(&texts).map(|(k, v)| format!("{k}\t{v}\t{v}\n")).collect();
        let mut kit = Kit::new("menu", Texts::parse(&texts), ui::skin::Look::default(), input);
        kit.settings.margin = 0.0;
        kit.settings.max_aspect = 10.0;
        kit.settings.hold = false;
        Game { kit, world: World::new(progress, &data) }
    }

    pub fn frame(&mut self, ui: &mut egui::Ui, dt: f32) {
        let ctx = ui.ctx().clone();
        let w = &mut self.world;
        self.kit.settings.scale = w.save.options.scale;
        self.kit.texts.lang = game_ui_kit::Lang::Pt;
        if w.atlas.is_none() {
            w.atlas = Some(Atlas::new(&ctx, &w.art));
        }
        let size = ctx.viewport_rect().size();
        w.scene.w = ((size.x / size.y.max(1.0) * crate::scene::ROWS as f32).ceil() as usize).clamp(320, 1000);
        w.update(&mut self.kit, dt.min(0.1), ctx.input(|i| i.focused));
        if !w.blind {
            let mut canvas = std::mem::take(&mut w.canvas);
            w.scene.draw(&w.art, &mut canvas);
            match &mut w.picture {
                Some(p) => p.set(canvas.clone(), egui::TextureOptions::NEAREST),
                None => w.picture = Some(ctx.load_texture("scene", canvas.clone(), egui::TextureOptions::NEAREST)),
            }
            w.canvas = canvas;
        }
        if let Some(p) = &w.picture {
            let all = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(p.id(), ctx.viewport_rect(), all, Color32::WHITE);
        }
        self.kit.input.typing = self.kit.screen() == "play" && w.session.as_ref().is_some_and(|s| matches!(s.phase, Phase::Typing | Phase::Preview(_)));
        self.kit.frame(ui, |p| ui::draw(p, w));
        if let Some(skin) = &mut self.kit.skin {
            w.sounds.extend(skin_sounds(skin.as_mut()));
        }
        w.after(&mut self.kit);
        for (text, kind) in std::mem::take(&mut w.toasts) {
            self.kit.toast(text, kind);
        }
    }
}

type Shelves = (Arc<Bank>, Arc<Art>, Option<String>);

/// Questions and drawings, read once: the tests open hundreds of games.
fn shelves(data: &Path) -> Shelves {
    static READ: OnceLock<Shelves> = OnceLock::new();
    let read = || {
        let (bank, problem) = match Bank::load(data) {
            Ok(b) => (b, None),
            Err(e) => (Bank::default(), Some(e)),
        };
        let mut art = Art::new();
        for p in &bank.packs {
            art.read_pack(&p.info.id, &p.folder);
        }
        (Arc::new(bank), Arc::new(art), problem)
    };
    READ.get_or_init(read).clone()
}

/// The skin only knows the sounds of the pieces: they are handed over through a shared shelf.
fn skin_sounds(_: &mut dyn game_ui_kit::Skin) -> Vec<Fx> {
    ui::skin::CUES.with(|c| std::mem::take(&mut *c.borrow_mut()))
}

impl World {
    fn new(progress: Option<&Path>, data: &Path) -> World {
        let (bank, art, problem) = shelves(data);
        let calendar = std::fs::read(data.join("calendario.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Calendar { start: Day(0), days: vec![] });
        let mut lines: HashMap<String, Vec<String>> = HashMap::new();
        for (k, v) in table(&std::fs::read_to_string(data.join("falas.txt")).unwrap_or_default()) {
            lines.entry(k.to_owned()).or_default().push(v.to_owned());
        }
        let shelf = progress.map(Shelf::new);
        let (mut save, broken) = shelf.as_ref().map_or((Save::default(), false), Shelf::load);
        if let Some(s) = &shelf {
            let _ = s.back_up();
        }
        let today = local_day();
        let mut toasts = vec![];
        if broken {
            toasts.push((if save == Save::default() { "save.lost" } else { "save.recovered" }.to_owned(), ToastKind::Bad));
        }
        if save.arrive(today) {
            toasts.push(("clock.back".to_owned(), ToastKind::Info));
        }
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let (y, m, _) = today.ymd();
        let mut w = World {
            bank,
            calendar,
            save,
            shelf,
            today,
            fixed_day: false,
            art,
            atlas: None,
            picture: None,
            canvas: egui::ColorImage::default(),
            scene: Scene::new(),
            session: None,
            field: Field::default(),
            finished: None,
            sounds: vec![],
            say: Say::default(),
            refused: None,
            landed: None,
            missed: false,
            lines,
            luck: Luck(seed),
            pack: String::new(),
            month: (y, m),
            dispute: None,
            wanted: None,
            tab: 0,
            finds_tab: 0,
            news: News::Idle,
            answers: None,
            data: progress.map(Path::to_owned),
            quit: false,
            tick: 0,
            clock: 0.0,
            toasts,
            problem,
            blind: false,
        };
        w.write();
        w
    }

    /// Tests and photos choose the day.
    pub fn set_day(&mut self, day: Day) {
        (self.today, self.fixed_day) = (day, true);
        let (y, m, _) = day.ymd();
        self.month = (y, m);
        self.save.arrive(day);
    }

    pub fn write(&mut self) {
        if let Some(s) = &self.shelf {
            if s.write(&self.save).is_err() {
                self.toasts.push(("save.failed".into(), ToastKind::Bad));
            }
        }
    }

    // ------------------------------------------------------------------ matches

    pub fn daily(&self) -> Option<&Match> {
        self.save.daily.get(&self.today.to_string())
    }

    /// Days before today with questions and without a finished match.
    pub fn is_missed(&self, day: Day) -> bool {
        day < self.today && day >= self.calendar.start && self.calendar.questions(day).is_some() && !self.save.daily.get(&day.to_string()).is_some_and(Match::done)
    }

    /// Goes to the match of this mode: the one left in the middle, or a new one.
    pub fn play(&mut self, kit: &mut Kit, mode: Mode, inside_out: bool) {
        let kept = match &mode {
            Mode::Daily(d) | Mode::Archive(d) => self.save.daily.get(&d.to_string()).cloned(),
            Mode::Endless(_) => self.save.endless.clone().filter(|m| m.mode == mode),
            _ => self.save.current.clone().filter(|m| m.mode == mode && m.inside_out == inside_out),
        };
        if let Some(m) = kept {
            if m.done() { self.show(kit, m, None) } else { self.begin(kit, m) }
            return;
        }
        let other = match &mode {
            Mode::Daily(_) | Mode::Archive(_) => false,
            Mode::Endless(_) => self.save.endless.is_some(),
            _ => self.save.current.is_some(),
        };
        if other {
            self.wanted = Some((mode, inside_out));
            let t = |k: &str| kit.texts.get(k);
            let texts = [t("ask.leave"), t("ask.leave.body"), t("ask.leave.yes"), t("ask.leave.no")];
            kit.confirm("leave", &texts[0], &texts[1], &texts[2], &texts[3]);
            return;
        }
        self.new_match(kit, mode, inside_out);
    }

    fn new_match(&mut self, kit: &mut Kit, mode: Mode, inside_out: bool) {
        let ids: Vec<String> = match &mode {
            Mode::Daily(d) | Mode::Archive(d) => self.calendar.questions(*d).unwrap_or_default().to_vec(),
            Mode::Free | Mode::Pack(_) => {
                let pack = if let Mode::Pack(id) = &mode { id.as_str() } else { GENERAL };
                let guarded = pick::guarded(&self.calendar, self.today);
                pick::choose(&self.bank, pack, inside_out, &self.save.seen, &guarded, &mut self.luck).into_iter().map(str::to_owned).collect()
            }
            Mode::Endless(id) => {
                let guarded = pick::guarded(&self.calendar, self.today);
                pick::next(&self.bank, id, &[], &self.save.seen, &guarded, &mut self.luck).into_iter().map(str::to_owned).collect()
            }
        };
        let ids: Vec<&str> = ids.iter().map(String::as_str).filter(|id| self.bank.question(id).is_some()).collect();
        if ids.is_empty() {
            return;
        }
        let m = session::new_match(&self.bank, mode, inside_out, &ids);
        self.begin(kit, m);
    }

    fn begin(&mut self, kit: &mut Kit, m: Match) {
        let s = Session::new(m, &self.bank, &self.save.own, self.save.options.clock);
        self.scene.inside_out = s.play.inside_out;
        self.scene.endless = s.play.is_endless();
        self.scene.depth = s.play.points() as f32;
        self.scene.face = Face::Calm;
        self.scene.props = match &s.play.mode {
            Mode::Pack(id) | Mode::Endless(id) => self.bank.pack(id).map_or(vec![], |p| p.info.decor.props.iter().map(|n| format!("{id}/{n}")).collect()),
            _ => vec![],
        };
        self.session = Some(s);
        self.finished = None;
        self.opened();
        kit.go("play");
    }

    /// A question has just come to the screen.
    fn opened(&mut self) {
        self.field.clear();
        self.refused = None;
        self.landed = None;
        self.missed = false;
        self.say = Say::default();
        self.scene.face = Face::Calm;
        self.tick = 6;
        if let Some(s) = &mut self.session {
            if let Some(r) = s.play.rounds.get(s.at) {
                let id = r.question.clone();
                self.save.see(&id);
            }
        }
        self.keep();
    }

    /// Writes the match in the middle, so that closing the window loses nothing.
    pub fn keep(&mut self) {
        let Some(s) = &self.session else { return };
        match &s.play.mode {
            Mode::Daily(d) | Mode::Archive(d) => {
                self.save.daily.insert(d.to_string(), s.play.clone());
            }
            Mode::Endless(_) => self.save.endless = Some(s.play.clone()),
            _ => self.save.current = Some(s.play.clone()),
        }
        self.write();
    }

    pub fn say(&mut self, moment: &str) {
        let Some(all) = self.lines.get(moment) else { return };
        let mut free: Vec<&String> = all.iter().filter(|l| !self.save.said.contains(l)).collect();
        if free.is_empty() {
            self.save.said.retain(|s| !all.contains(s));
            free = all.iter().collect();
        }
        let line = free[self.luck.below(free.len())].clone();
        self.save.said.push(line.clone());
        self.say = Say { text: line, age: 0.0 };
    }

    pub fn react(&mut self, e: Event) {
        match e {
            Event::Started => self.sounds.push(Fx::Start),
            Event::Accepted { points, trap, .. } => {
                self.sounds.push(Fx::Jump);
                self.scene.dig(points, trap);
                self.keep();
            }
            Event::Refused(why) => {
                self.sounds.push(Fx::Refused);
                self.scene.face = Face::Meh;
                self.scene.jolt(0.6);
                self.refused = Some((why, 0.0));
                self.field.clear();
            }
            Event::Asked => {
                self.sounds.push(Fx::Asked);
                self.scene.face = Face::Side;
            }
            Event::TimeOut => {
                self.sounds.push(Fx::TimeOut);
                self.scene.face = Face::Dizzy;
                self.missed = true;
                self.landed = Some(0.0);
                self.say("0");
                self.keep();
            }
            Event::Nothing => {}
        }
    }

    pub fn submit(&mut self) {
        let Some(s) = &mut self.session else { return };
        let e = s.submit(&self.field.text, &self.bank);
        self.react(e);
    }

    pub fn choose(&mut self, which: Option<usize>) {
        let Some(s) = &mut self.session else { return };
        let e = s.choose(which, &self.bank);
        self.react(e);
    }

    pub fn next(&mut self, kit: &mut Kit) {
        let Some(s) = &mut self.session else { return };
        if let (Mode::Endless(id), true) = (&s.play.mode, s.play.lamps() > 0) {
            let guarded = pick::guarded(&self.calendar, self.today);
            let played: Vec<String> = s.play.rounds.iter().map(|r| r.question.clone()).collect();
            let found = pick::next(&self.bank, id, &played, &self.save.seen, &guarded, &mut self.luck);
            if let Some(q) = found.map(str::to_owned) {
                s.add(&self.bank, &q);
            }
        }
        s.next(&self.bank, &self.save.own);
        if s.phase != Phase::Over {
            self.opened();
            return;
        }
        let m = s.play.clone();
        self.session = None;
        let book = m.mode.book(m.inside_out);
        let before = self.save.books.get(&book).map(|b| b.best);
        self.save.finish(&m, self.today);
        match &m.mode {
            Mode::Daily(d) | Mode::Archive(d) => {
                self.save.daily.insert(d.to_string(), m.clone());
            }
            Mode::Endless(_) => self.save.endless = None,
            _ => self.save.current = None,
        }
        self.write();
        if let Some(s) = &self.shelf {
            let _ = s.back_up();
        }
        self.sounds.push(Fx::End);
        let band = match m.points() {
            n if m.is_endless() => ["low", "mid", "high", "top"][[300, 900, 2000].iter().filter(|least| n >= **least).count()],
            700.. => "top",
            450..700 => "high",
            200..450 => "mid",
            _ => "low",
        };
        self.say(&format!("end.{}{band}", if m.is_endless() { "inf." } else if m.inside_out { "rev." } else { "" }));
        self.show(kit, m, before);
    }

    /// Opens the page of a finished match, on its best round.
    fn show(&mut self, kit: &mut Kit, play: Match, record: Option<u32>) {
        self.scene.inside_out = play.inside_out;
        self.scene.endless = play.is_endless();
        self.scene.depth = play.points() as f32;
        self.scene.face = if play.points() >= 200 { Face::Joy } else { Face::Calm };
        self.scene.lamp = 1.0;
        let row = (0..play.rounds.len()).rev().max_by_key(|n| play.rounds[*n].points()).unwrap_or(0);
        self.finished = Some(Finished { play, record, row });
        kit.go("result");
        kit.set_focus("again");
    }

    pub fn accept(&mut self, tier: Tier) -> u32 {
        let (Some(f), Some((round, which))) = (&mut self.finished, self.dispute.take()) else { return 0 };
        let Some(q) = self.bank.question(&f.play.rounds[round].question) else { return 0 };
        let points = score::points(q, &Hit::Own(0), tier, f.play.inside_out);
        self.save.accept(&mut f.play, round, which, tier, points, self.today);
        f.row = round;
        self.scene.depth = f.play.points() as f32;
        self.write();
        points
    }

    // ------------------------------------------------------------------ time

    fn update(&mut self, kit: &mut Kit, dt: f32, focused: bool) {
        self.clock += dt;
        if self.clock > 1.0 {
            self.clock = 0.0;
            let now = if self.fixed_day { self.today } else { local_day() };
            if now != self.today {
                self.today = now;
                let back = self.save.arrive(now);
                self.toasts.push((if back { "clock.back" } else { "new.day" }.into(), ToastKind::Info));
                self.write();
            }
        }
        let screen = kit.screen().to_owned();
        self.scene.calm = self.save.options.calm;
        self.scene.at_home = !matches!(screen.as_str(), "play" | "pause" | "result" | "contest" | "tier") && self.session.is_none() && self.finished.is_none();
        self.scene.below = !matches!(screen.as_str(), "menu" | "sheet");
        self.scene.dim = match screen.as_str() {
            "menu" | "play" => 0.0,
            "result" => 0.25,
            _ => 0.74,
        };
        if let Some(yes) = kit.answer("leave") {
            if let Some((mode, inside_out)) = self.wanted.take().filter(|_| yes) {
                if matches!(mode, Mode::Endless(_)) { self.save.endless = None } else { self.save.current = None }
                self.new_match(kit, mode, inside_out);
            }
        }
        if kit.answer("quit") == Some(true) {
            self.quit = true;
        }
        self.say.age += dt;
        if let Some((_, age)) = &mut self.refused {
            *age += dt;
            if *age > 0.7 && self.scene.face == Face::Meh {
                self.scene.face = Face::Calm;
            }
        }
        if screen == "play" {
            self.play_time(kit, dt, focused);
        }
        for beat in self.scene.update(dt) {
            match beat {
                Beat::Passed(n) => self.sounds.push(Fx::Pass(n as u8)),
                Beat::Landed => self.land(),
            }
        }
        if let Some(t) = &mut self.landed {
            *t += dt;
        }
        self.hear();
    }

    fn play_time(&mut self, kit: &mut Kit, dt: f32, focused: bool) {
        let Some(s) = &mut self.session else { return };
        let running = matches!(s.phase, Phase::Preview(_) | Phase::Typing);
        if running && !focused {
            kit.open("pause");
            return;
        }
        let e = s.tick(dt, &self.field.text, &self.bank);
        let left = s.left;
        self.scene.lamp = if s.phase == Phase::Reveal && !self.missed { 1.0 } else { s.fraction() };
        if s.phase == Phase::Typing && left.is_finite() && (left.ceil() as i32) < self.tick && left <= 5.0 {
            self.tick = left.ceil() as i32;
            self.sounds.push(Fx::Tick);
        }
        self.react(e);
    }

    fn land(&mut self) {
        let Some(s) = &self.session else { return };
        let Some(g) = s.play.rounds.get(s.at).and_then(|r| r.given.clone()) else { return };
        let step = score::step(g.points, s.play.inside_out);
        let (inside_out, trap) = (s.play.inside_out, g.tier == Tier::Trap && !s.play.inside_out);
        self.landed = Some(0.0);
        self.scene.face = if trap { Face::Meh } else { [Face::Calm, Face::Calm, Face::Joy, Face::Joy, Face::Joy][step] };
        self.sounds.push(Fx::Land(if trap { 5 } else { step as u8 }));
        self.scene.burst([0, 8, 18, 34, 70][if trap { 1 } else { step }], ui::TIER_COLORS[if trap { 5 } else { step }]);
        if step >= 3 {
            self.scene.hop();
        }
        if step == 4 {
            self.scene.burst(40, CREAM);
        }
        self.say(&if inside_out { format!("rev.{step}") } else { g.tier.points().to_string() });
    }

    /// Screens may leave the match without a word: Esc, or the pause.
    fn after(&mut self, kit: &mut Kit) {
        if kit.take_back_at_root() {
            match kit.screen() {
                "play" => {
                    let running = self.session.as_ref().is_some_and(|s| matches!(s.phase, Phase::Preview(_) | Phase::Typing | Phase::Asking(_)));
                    if running {
                        self.keep();
                    }
                    kit.open("pause");
                }
                "result" => self.go_home(kit),
                "menu" => {
                    let t = |k: &str| kit.texts.get(k);
                    let texts = [t("ask.quit"), t("ask.quit.body"), t("ask.quit.yes"), t("ask.quit.no")];
                    kit.confirm("quit", &texts[0], &texts[1], &texts[2], &texts[3]);
                }
                _ => {}
            }
        }
        for (text, _) in &mut self.toasts {
            if !text.contains(' ') {
                *text = kit.texts.get(text);
            }
        }
    }

    pub fn go_home(&mut self, kit: &mut Kit) {
        self.keep();
        self.session = None;
        self.finished = None;
        self.dispute = None;
        self.scene.lamp = 1.0;
        kit.go("menu");
    }

    // ------------------------------------------------------------------ update

    pub fn look_for_update(&mut self) {
        let (tx, rx) = channel();
        self.answers = Some(rx);
        self.news = News::Checking;
        std::thread::spawn(move || tx.send(Answer::Checked(update::check())));
    }

    pub fn install(&mut self) {
        let (News::Found(release), Some(data)) = (self.news.clone(), self.data.clone()) else { return };
        let (tx, rx) = channel();
        self.answers = Some(rx);
        self.news = News::Installing;
        self.write();
        std::thread::spawn(move || tx.send(Answer::Installed(update::install(&data, &release))));
    }

    fn hear(&mut self) {
        let Some(a) = self.answers.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.answers = None;
        self.news = match a {
            Answer::Checked(Ok(Some(r))) => News::Found(r),
            Answer::Checked(Ok(None)) => News::None,
            Answer::Installed(Ok(())) => {
                self.quit = true;
                News::Installing
            }
            Answer::Checked(Err(e)) | Answer::Installed(Err(e)) => News::Failed(e),
        };
    }
}

impl game_ui_kit::crawl::Game for Game {
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = ui.input(|i| i.stable_dt);
        self.frame(ui, dt);
    }

    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }

    fn setup(&mut self, ctx: &egui::Context) {
        ctx.set_fonts(ui::skin::fonts());
    }
}
