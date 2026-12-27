//! The whole interface used by the machine, once with each device, and every label in every size.

use std::collections::BTreeSet;

use cafundo::demo;
use cafundo::game::Game;
use cafundo_core::judge::Hit;
use cafundo_core::save::Mode;
use cafundo_core::session::Phase;
use game_ui_kit::crawl::{Driver, Hand, Report, crawl_with};
use game_ui_kit::Action;

const WIDE: [f32; 2] = [3440.0, 1440.0];

fn playing(inside_out: bool) -> Game {
    let mut g = demo::veteran();
    let mode = if inside_out { Mode::Free } else { Mode::Daily(demo::today()) };
    g.world.play(&mut g.kit, mode, inside_out);
    if let Some(s) = &mut g.world.session {
        s.start_now();
    }
    g
}

fn asking() -> Game {
    let mut g = playing(false);
    if let Some(s) = &mut g.world.session {
        s.phase = Phase::Asking((3..6).map(Hit::Ranked).collect());
    }
    g
}

fn answered(inside_out: bool) -> Game {
    let mut g = playing(inside_out);
    let name = g.world.session.as_ref().and_then(|s| s.question(&g.world.bank)).map(|q| q.answers.last().unwrap().name.clone()).unwrap();
    g.world.field.insert(&name);
    g.world.submit();
    g.world.scene.skip();
    g
}

fn result() -> Game {
    demo::result(Mode::Free, false)
}

fn paused() -> Game {
    let mut g = playing(false);
    g.kit.open("pause");
    g
}

/// Enough of them to need the wheel.
fn some_rares() -> Game {
    let mut g = demo::veteran();
    g.world.save.rare.truncate(12);
    g
}

fn walk(hand: Hand) -> Report {
    let makes: [fn() -> Game; 10] = [|| demo::endless("jogos", 8), || demo::endless_result("gerais"), some_rares, demo::fresh, || playing(false), asking, || answered(false), result, paused, || demo::result(Mode::Daily(demo::today()), false)];
    let mut all = Report::default();
    for mut one in std::thread::scope(|s| makes.map(|make| s.spawn(move || crawl_with(&make, WIDE, hand))).map(|t| t.join().unwrap())) {
        all.problems.append(&mut one.problems);
        all.places.append(&mut one.places);
        all.used += one.used;
    }
    // Enter reaches the field before the button does, and starts the clock: a_whole_match_on_the_keyboard proves it.
    all.problems.retain(|p| !(hand == Hand::Keyboard && p.contains("play: acionar \"send\"")));
    all.problems.sort();
    all.problems.dedup();
    all
}

#[test]
fn everything_is_reached_with_each_device() {
    demo::BLIND.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut out = serde_json::Map::new();
    let mut problems = vec![];
    let hands = [("mouse", Hand::Mouse), ("teclado", Hand::Keyboard), ("controle", Hand::Gamepad)];
    let reports: Vec<Report> = std::thread::scope(|s| hands.map(|(_, h)| s.spawn(move || walk(h))).map(|t| t.join().unwrap()).into());
    for ((name, _), r) in hands.iter().zip(reports) {
        println!("{name}: {} places, {} pieces used\n  {:?}", r.places.len(), r.used, r.places);
        out.insert((*name).into(), serde_json::json!({ "telas": r.places.len(), "usados": r.used, "problemas": r.problems, "lugares": r.places }));
        problems.extend(r.problems.into_iter().map(|p| format!("{name}: {p}")));
    }
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ui/navegacao.json");
    std::fs::write(docs, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    assert!(problems.is_empty(), "{} problems\n{}", problems.len(), problems.join("\n"));
}

/// Labels that leave their piece or the screen, in every screen and size.
#[test]
fn every_text_fits() {
    demo::BLIND.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut bad = BTreeSet::new();
    for size in [WIDE, [1920.0, 1080.0]] {
        for scale in [0.8, 1.0, 1.25, 1.5, 2.0] {
            let screens = ["menu", "play", "avesso", "asking", "answered", "answered avesso", "result", "result avesso", "pause", "pack", "packs", "reverse", "endless", "infinite", "infinite answered", "infinite result", "archive", "finds 0", "finds 1", "options 0", "options 1", "options 2", "options 3", "contest", "tier"];
            for screen in screens {
                let mut g = match screen {
                    "play" => playing(false),
                    "avesso" => playing(true),
                    "asking" => asking(),
                    "answered" => answered(false),
                    "answered avesso" => answered(true),
                    "result" | "contest" | "tier" => result(),
                    "result avesso" => demo::result(Mode::Free, true),
                    "pause" => playing(false),
                    "infinite" => demo::endless("biblia", 24),
                    "infinite answered" => {
                        let mut g = demo::endless("biblia", 9);
                        g.world.react(cafundo_core::session::Event::TimeOut);
                        g
                    }
                    "infinite result" => demo::endless_result("biblia"),
                    _ => demo::veteran(),
                };
                let (name, tab) = screen.split_once(' ').map_or((screen, 0), |(a, b)| (a, b.parse().unwrap_or(0)));
                (g.world.tab, g.world.finds_tab, g.world.pack) = (tab, tab, "biblia".into());
                g.world.save.options.scale = scale;
                if name == "tier" {
                    g.world.dispute = Some((6, 0));
                }
                if matches!(name, "pause" | "pack" | "packs" | "reverse" | "endless" | "archive" | "finds" | "options" | "contest" | "tier") {
                    g.kit.open(name);
                }
                let mut d = Driver::new(g, size);
                d.wait(20);
                let edge = d.ctx.viewport_rect();
                let log = d.game.kit.log.clone();
                for text in log.iter().filter(|i| i.kind == "text") {
                    let place = format!("{size:?} {scale} {screen}: \"{}\" ({})", text.text, text.id);
                    if !edge.contains_rect(text.rect) && text.clip.intersects(text.rect) && !edge.contains_rect(text.clip.intersect(text.rect)) {
                        bad.insert(format!("{place} leaves the screen"));
                    }
                    if text.text.starts_with('?') && text.text.len() > 2 {
                        bad.insert(format!("{place} has no text"));
                    }
                    let owner = text.id.rsplit_once('.').map_or("", |(o, _)| o);
                    if log.iter().any(|b| b.kind == "button" && b.id == owner && !b.rect.expand(2.0).contains_rect(text.rect)) {
                        bad.insert(format!("{place} leaves its button"));
                    }
                }
                let texts: Vec<_> = log.iter().filter(|i| i.kind == "text").collect();
                for (n, a) in texts.iter().enumerate() {
                    for b in &texts[n + 1..] {
                        let both = a.rect.intersect(b.rect);
                        if both.width() > 3.0 && both.height() > a.rect.height().min(b.rect.height()) * 0.35 && a.clip.contains_rect(both) && b.clip.contains_rect(both) {
                            bad.insert(format!("{size:?} {scale} {screen}: \"{}\" over \"{}\"", a.text, b.text));
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} problems\n{}", bad.len(), bad.into_iter().collect::<Vec<_>>().join("\n"));
}

/// Writes on the keyboard as Windows delivers it: the key, then the text.
fn write(d: &mut Driver<Game>, text: &str) {
    for c in text.chars() {
        d.step(vec![egui::Event::Text(c.to_string())]);
    }
}

fn key(d: &mut Driver<Game>, key: egui::Key) {
    for pressed in [true, false] {
        d.step(vec![egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }]);
    }
}

/// A whole match only with the keyboard, writing before the question is ready and skipping the way down.
#[test]
fn a_whole_match_on_the_keyboard() {
    let mut d = Driver::new(demo::fresh(), WIDE);
    key(&mut d, egui::Key::Enter);
    d.wait(4);
    assert_eq!(d.game.kit.screen(), "play", "the main action of the first screen is the day");
    for n in 0..7 {
        let w = &d.game.world;
        let s = w.session.as_ref().unwrap();
        assert_eq!(s.at, n);
        let name = s.question(&w.bank).unwrap().answers[n].name.to_lowercase();
        write(&mut d, "xxyyzz");
        assert_eq!(d.game.world.session.as_ref().unwrap().phase, Phase::Typing, "writing starts the clock");
        key(&mut d, egui::Key::Enter);
        assert_eq!(d.game.world.session.as_ref().unwrap().phase, Phase::Typing, "a refused answer does not end the round");
        assert!(d.game.world.field.text.is_empty(), "the field is ready for another");
        write(&mut d, &name);
        key(&mut d, egui::Key::Enter);
        assert_eq!(d.game.world.session.as_ref().unwrap().phase, Phase::Reveal, "{name}");
        d.wait(3);
        key(&mut d, egui::Key::Enter);
        d.wait(3);
        assert!(d.game.world.landed.is_some(), "Enter skips the way down: {:?} {} {:?} {n}", d.game.kit.screen(), d.game.world.scene.is_digging(), d.game.world.session.as_ref().map(|s| (s.at, s.phase.clone())));
        key(&mut d, egui::Key::Enter);
        d.wait(3);
    }
    assert_eq!(d.game.kit.screen(), "result");
    assert!(d.game.world.finished.as_ref().unwrap().play.points() >= 70);
    assert_eq!(d.game.world.save.streak(demo::today()), 1);
    key(&mut d, egui::Key::Escape);
    d.wait(3);
    assert_eq!(d.game.kit.screen(), "menu");
}

/// Letters that would move the focus or press buttons somewhere else only write here.
#[test]
fn every_letter_only_writes() {
    let mut d = Driver::new(playing(false), WIDE);
    for (k, c) in [(egui::Key::W, "w"), (egui::Key::A, "a"), (egui::Key::S, "s"), (egui::Key::D, "d"), (egui::Key::E, "e"), (egui::Key::Q, "q"), (egui::Key::Space, " "), (egui::Key::R, "ã")] {
        let event = |pressed| egui::Event::Key { key: k, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        d.step(vec![event(true), egui::Event::Text(c.into())]);
        d.step(vec![event(false)]);
    }
    assert_eq!(d.game.world.field.text, "wasdeq ã");
    assert_eq!(d.game.kit.screen(), "play");
    assert_eq!(d.game.world.session.as_ref().unwrap().phase, Phase::Typing);
}

/// The controller writes on the letters of the screen, and the pause hides the question and stops the clock.
#[test]
fn controller_and_pause() {
    let mut d = Driver::new(playing(false), WIDE);
    d.act(Hand::Gamepad, Action::Down, 0);
    d.wait(2);
    assert!(d.game.kit.focus().is_some_and(|f| f.starts_with("key") || f.starts_with("pad")), "{:?}", d.game.kit.focus());
    d.act(Hand::Gamepad, Action::Confirm, 0);
    assert_eq!(d.game.world.field.text.chars().count(), 1);
    key(&mut d, egui::Key::Escape);
    d.wait(3);
    assert_eq!(d.game.kit.screen(), "pause");
    let left = d.game.world.session.as_ref().unwrap().left;
    d.wait(60);
    assert_eq!(d.game.world.session.as_ref().unwrap().left, left, "the clock waits");
    assert!(!d.game.kit.log.iter().any(|i| i.id.starts_with("question")), "the question is hidden");
}

/// A slow mouse walks less than a point in each frame: the item lights up from its first line to the last, not beside it.
#[test]
fn slow_mouse_lights_what_is_under_it() {
    let mut d = Driver::new(demo::veteran(), WIDE);
    d.wait(3);
    let focus = d.game.kit.focus().unwrap().to_owned();
    assert!(d.item(&focus).unwrap().lit, "the focus shows before anyone touches the mouse");
    let rect = d.item("free").unwrap().rect;
    d.act(Hand::Keyboard, Action::Up, 0);
    d.point(rect.right_top() + egui::vec2(60.0, -3.0));
    let mut y = rect.top() - 3.0;
    while y < rect.bottom() + 3.0 {
        d.point(egui::pos2(rect.left() + 20.0, y));
        // egui gives the edge itself to the item: only what is clearly in or out counts.
        if (y - rect.top()).abs() > 0.5 && (y - rect.bottom()).abs() > 0.5 {
            assert_eq!(d.item("free").unwrap().lit, rect.y_range().contains(y), "{} below the top of the item", y - rect.top());
        }
        y += 0.4;
    }
    d.act(Hand::Keyboard, Action::Down, 0);
    let focus = d.game.kit.focus().unwrap().to_owned();
    assert!(d.item(&focus).unwrap().lit, "the keys came back and the focus is dark");
    d.point(egui::pos2(rect.left() + 20.3, y - 0.4));
    assert_eq!(d.game.kit.input.device, game_ui_kit::Device::Keyboard, "a tremor of the mouse took the turn of the keys");
}
