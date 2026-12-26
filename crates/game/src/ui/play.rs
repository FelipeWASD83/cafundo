//! The match: the question and what is being typed rule the screen. The time is told by the fuse, by the lamp and by
//! the sound, in this order.

use cafundo_core::bank::Tier;
use cafundo_core::session::Phase;
use egui::{Align2, Color32, FontId, Key, Rect, pos2, vec2};
use game_ui_kit::{Action, Device, Page, Pen};

use super::skin::{self, FOCUS, INK, PAPER, PLUM, SOFT, SUN};
use super::{TIER_ART, TIER_COLORS, art, menu, piece, tier_art};
use crate::game::World;
use crate::scene::{EYE, ROWS};
use crate::sound::Fx;

/// Colours of the slabs of a match. Inside out they turn over: light slab, dark letters.
pub struct Ink {
    pub fill: Color32,
    pub lit: Color32,
    pub text: Color32,
    pub soft: Color32,
}

pub fn ink(inside_out: bool) -> Ink {
    if inside_out {
        Ink { fill: PAPER, lit: Color32::WHITE, text: INK, soft: Color32::from_rgb(112, 58, 92) }
    } else {
        Ink { fill: PLUM, lit: skin::PLUM_LIT, text: PAPER, soft: SOFT }
    }
}

/// Biggest of these letters with which the text fits in `rows` rows.
fn fitted(pen: &Pen, text: &str, wide: f32, rows: usize, big: bool) -> FontId {
    let all = [skin::big(pen.painter), skin::head(pen.painter), skin::body(pen.painter)];
    let fits = |f: &FontId| pen.painter.layout(text.to_owned(), f.clone(), PAPER, wide).rows.len() <= rows;
    all.iter().skip(usize::from(!big)).find(|f| fits(f)).unwrap_or(&all[2]).clone()
}

/// Text in the middle of a column, over as many rows as it needs. Returns where it ends.
fn centered(pen: &mut Pen, text: &str, font: FontId, c: Color32, x: f32, mut y: f32, wide: f32) -> f32 {
    let g = pen.painter.layout(text.to_owned(), font.clone(), c, wide);
    let rows: Vec<(String, f32)> = g.rows.iter().map(|r| (r.text().trim().to_owned(), r.height())).collect();
    for (row, high) in rows {
        pen.text(pos2(x, y), Align2::CENTER_TOP, row, font.clone(), c);
        y += high;
    }
    y
}

struct Room {
    all: Rect,
    /// Column of the question.
    column: Rect,
    /// Units for one pixel of the drawing.
    a: f32,
    big_letters: bool,
}

fn room(p: &Page, w: &World) -> Room {
    let all = p.ui.max_rect();
    let a = all.height() / ROWS as f32;
    let left = all.left() + (w.scene.column() + 66.0) * a;
    let big_letters = w.save.options.scale > 1.3;
    let right = all.right() - if big_letters { 140.0 } else { 200.0 };
    let width = (right - left).min(1360.0);
    // In the middle of the screen when Bolota leaves room for it.
    let x = (all.center().x - width / 2.0).max(left);
    let column = Rect::from_min_max(pos2(x, all.top()), pos2(x + width, all.bottom()));
    Room { all, column, a, big_letters }
}

pub fn draw(p: &mut Page, w: &mut World) {
    let Some(phase) = w.session.as_ref().map(|s| s.phase.clone()) else {
        w.go_home(p.kit);
        return;
    };
    let r = room(p, w);
    top(p, w, &r);
    ruler(p, w, &r);
    match phase {
        Phase::Preview(_) | Phase::Typing | Phase::Asking(_) => ask(p, w, &r, &phase),
        Phase::Reveal => reveal(p, w, &r),
        Phase::Over => {}
    }
    if !r.big_letters {
        speech(p, w, &r);
    }
}

/// Seven rounds with what each one gave, the warning of the turned rule and the pause.
fn top(p: &mut Page, w: &mut World, r: &Room) {
    let Some(s) = &w.session else { return };
    let (inside_out, at) = (s.play.inside_out, s.at);
    let flag = p.t("flag");
    let rounds = s.play.rounds.clone();
    let shown = if matches!(s.phase, Phase::Reveal) && w.landed.is_none() { at } else { rounds.len() };
    let endless = s.play.is_endless();
    if endless {
        lamps(p, w, r, s.play.lamps_after(shown), at + 1);
    } else {    p.draw("rounds", false, |pen| {
        let gap = 58.0;
        let bar = Rect::from_center_size(pos2(r.column.center().x, r.all.top() + 48.0), vec2(gap * 7.0 + 16.0, 60.0));
        let c = ink(inside_out);
        skin::slab(pen, bar, c.fill, INK, c.lit);
        for (n, round) in rounds.iter().enumerate() {
            let at_ = pos2(bar.left() + 8.0 + gap * (n as f32 + 0.5), bar.center().y);
            if n == at {
                pen.painter.rect_filled(Rect::from_center_size(at_, vec2(gap - 6.0, 52.0)), 0.0, if inside_out { SUN } else { skin::PLUM_LIT });
            }
            // The object of this round only shows up when Bolota gets there.
            let hidden = cafundo_core::save::Round::default();
            menu::mark(pen, w, if n >= shown { &hidden } else { round }, inside_out, at_);
        }
    });
    }
    if inside_out {
        p.draw("flag", false, |pen| {
            let f = if r.big_letters { skin::small(pen.painter) } else { skin::body(pen.painter) };
            let g = pen.painter.layout_no_wrap(flag.clone(), f.clone(), INK).size();
            let bar = Rect::from_center_size(pos2(r.column.center().x, r.all.top() + 84.0 + g.y / 2.0 + 12.0), g + vec2(56.0, 6.0));
            skin::slab(pen, bar, SUN, INK, Color32::WHITE);
            pen.text(bar.center(), Align2::CENTER_CENTER, &flag, f, INK);
        });
    }
    let label = p.t("hint.pause");
    let place = pause_place(r);
    let face = |pen: &mut Pen, rect: Rect, focused: bool| {
        skin::slab(pen, rect, if focused { skin::PLUM_HOT } else { PLUM }, INK, skin::PLUM_LIT);
        let d = skin::dot(pen.painter);
        pen.icon(rect.shrink(18.0), PAPER, |q, b, c| {
            for side in [-1.0, 1.0] {
                q.rect_filled(Rect::from_center_size(b.center() + vec2(side * d * 2.5, 0.0), vec2(d * 3.0, d * 9.0)), 0.0, c);
            }
        });
    };
    // Only the mouse stops here. For the others it is Esc or B, and Enter never pauses by accident.
    if !on_pause(p, r) {
        p.draw("pause", false, |pen| face(pen, place, false));
        return;
    }
    let hit = p.at(place, |p| {
        p.tip(label).item("pause", place.size(), |pen, rect, st| {
            face(pen, rect, st.focused);
            skin::aim(pen, rect, st);
        })
    });
    if hit {
        p.kit.open("pause");
    }
}

/// What keeps a hole with no bottom going, and how many questions it has had.
fn lamps(p: &mut Page, w: &World, r: &Room, lit: u32, question: usize) {
    let label = p.kit.texts.fill("question.number", &[&question.to_string()]);
    p.draw("lamps", false, |pen| {
        let f = skin::small(pen.painter);
        let long = pen.painter.layout_no_wrap(label.clone(), f.clone(), PAPER).size().x;
        let gap = 48.0;
        let most = cafundo_core::save::LAMPS;
        let bar = Rect::from_center_size(pos2(r.column.center().x, r.all.top() + 48.0), vec2(gap * most as f32 + long + 48.0, 64.0));
        skin::slab(pen, bar, PLUM, INK, skin::PLUM_LIT);
        for n in 0..most {
            let at = pos2(bar.left() + 12.0 + gap * (n as f32 + 0.5), bar.center().y);
            art(pen, w, if n < lit { "lamp_on" } else { "lamp_off" }, at, 1.2);
        }
        pen.text(pos2(bar.right() - 20.0, bar.center().y), Align2::RIGHT_CENTER, &label, f, PAPER);
    });
}

/// How deep the match is, with the record of this mode marked on the way.
fn ruler(p: &mut Page, w: &World, r: &Room) {
    let Some(s) = &w.session else { return };
    let inside_out = s.play.inside_out;
    let best = w.save.books.get(&s.play.mode.book(inside_out)).map(|b| b.best);
    let endless = s.play.is_endless();
    let (of, record) = (p.t(if endless { "points.free" } else { "points.of" }), p.t("ruler.best"));
    let depth = w.scene.depth.round();
    // With no bottom the ruler always goes a little past the record and past Bolota.
    let whole = if endless { ((best.unwrap_or(0) as f32 + 100.0).max(depth + 200.0) / 100.0).ceil().max(7.0) * 100.0 } else { 700.0 };
    let every = [100.0, 500.0, 1000.0, 5000.0].into_iter().find(|e| whole / e <= 12.0).unwrap_or(20000.0);
    p.draw("points", false, |pen| {
        let x = (r.column.right() + 90.0).min(r.all.right() - if r.big_letters { 70.0 } else { 134.0 });
        let (top, bottom) = (r.all.top() + 170.0, r.all.bottom() - 60.0);
        let c = ink(inside_out);
        let plate = Rect::from_center_size(pos2(x, r.all.top() + 80.0), vec2(if r.big_letters { 104.0 } else { 118.0 }, 122.0));
        skin::slab(pen, plate, c.fill, INK, c.lit);
        let number = if depth >= 1000.0 { skin::head(pen.painter) } else { skin::big(pen.painter) };
        pen.text(plate.center() - vec2(0.0, 18.0), Align2::CENTER_CENTER, format!("{depth:.0}"), number, c.text);
        pen.text(plate.center() + vec2(0.0, 36.0), Align2::CENTER_CENTER, &of, skin::small(pen.painter), c.soft);
        let d = skin::dot(pen.painter);
        let track = Rect::from_min_max(pos2(x - d * 3.0, top), pos2(x + d * 3.0, bottom));
        pen.painter.rect_filled(track.expand(d), 0.0, INK);
        pen.painter.rect_filled(track, 0.0, Color32::from_rgb(98, 62, 84));
        // Deeper is down; on the way home the track fills upwards.
        let y = |v: f32| {
            let k = (v / whole).clamp(0.0, 1.0);
            if inside_out { bottom - (bottom - top) * k } else { top + (bottom - top) * k }
        };
        let here = y(depth);
        let filled = if inside_out { Rect::from_min_max(pos2(track.left(), here), track.max) } else { Rect::from_min_max(track.min, pos2(track.right(), here)) };
        pen.painter.rect_filled(filled, 0.0, if inside_out { SUN } else { skin::CORAL_LIT });
        for n in 1..(whole / every).ceil() as i32 {
            pen.painter.rect_filled(Rect::from_center_size(pos2(x, y(n as f32 * every)), vec2(d * 8.0, d)), 0.0, INK);
        }
        if let Some(b) = best.filter(|b| *b > 0) {
            let at = pos2(x + d * 6.0, y(b as f32));
            skin::arrow(pen.painter, at - vec2(d * 2.0, 0.0), d, false, FOCUS);
            let g = pen.painter.layout_no_wrap(record.clone(), skin::small(pen.painter), PAPER).size();
            let plate = Rect::from_center_size(at + vec2(g.x / 2.0 + d * 6.0, 0.0), g + vec2(16.0, 4.0));
            if plate.right() < r.all.right() {
                pen.plate(plate, 0.0, INK, egui::Stroke::NONE);
                pen.text(plate.center(), Align2::CENTER_CENTER, &record, skin::small(pen.painter), PAPER);
            }
        }
        art(pen, w, "ball_0", pos2(x, here), 1.0);
    });
}

fn ask(p: &mut Page, w: &mut World, r: &Room, phase: &Phase) {
    let gamepad = matches!(p.kit.device(), Device::Gamepad(_));
    listen(p, w, phase);
    if r.big_letters && matches!(phase, Phase::Asking(_)) {
        // No room for both: the doubt takes the place of the question while the clock waits.
        choices(p, w, r, r.all.top() + if w.scene.inside_out { 130.0 } else { 90.0 });
        return;
    }
    let Some((s, q)) = w.session.as_ref().and_then(|s| s.question(&w.bank).map(|q| (s, q))) else { return };
    let inside_out = s.play.inside_out;
    let (text, what) = (q.text.clone(), q.what.clone());
    let (left, fraction, endless) = (s.left, s.fraction(), !s.total.is_finite());
    let fuse = s.fuse();
    let ready = if let Phase::Preview(t) = phase { Some(1.0 - t / cafundo_core::session::PREVIEW) } else { None };
    let typing = *phase == Phase::Typing;
    let hurry = typing && !endless && left <= 5.0;
    let c = ink(inside_out);
    let mut y = r.all.top() + if r.big_letters { if inside_out { 130.0 } else { 90.0 } } else if inside_out { 176.0 } else { 116.0 };
    // Big letters take the room of the gaps.
    let (gap, field) = if r.big_letters { (14.0, 72.0) } else { (26.0, 96.0) };
    if !r.big_letters && !gamepad {
        y += 70.0;
    }
    let wide = r.column.width();

    p.draw("question", false, |pen| {
        let font = fitted(pen, &text, wide - 60.0, 2, !r.big_letters);
        let small = skin::small(pen.painter);
        let high = |t: &str, f: &FontId, w: f32| pen.painter.layout(t.to_owned(), f.clone(), PAPER, w).size().y;
        let tall = high(&text, &font, wide - 60.0) + high(&what, &small, wide - 60.0) + if r.big_letters { 30.0 } else { 52.0 };
        let plate = Rect::from_min_size(pos2(r.column.left(), y), vec2(wide, tall));
        skin::slab(pen, plate, c.fill, INK, c.lit);
        let under = centered(pen, &text, font, c.text, plate.center().x, plate.top() + if r.big_letters { 10.0 } else { 18.0 }, wide - 60.0);
        centered(pen, &what, small, c.soft, plate.center().x, under + if r.big_letters { 4.0 } else { 10.0 }, wide - 60.0);
        y = plate.bottom() + gap;
    });

    // The field.
    let shake = w.refused.as_ref().filter(|(_, age)| *age < 0.3 && !w.scene.calm).map_or(0.0, |(_, age)| (age * 60.0).sin() * 10.0);
    let send = 96.0;
    let line = Rect::from_min_size(pos2(r.column.left() + shake, y), vec2(wide - send - 24.0, field));
    let hint = p.t("type.here");
    let (typed, caret, idle) = (w.field.text.clone(), w.field.caret, w.field.idle);
    p.draw("field", false, |pen| {
        let d = skin::dot(pen.painter);
        let (fill, letters, frame) = if inside_out { (INK, PAPER, SUN) } else { (PAPER, INK, FOCUS) };
        let frame = if hurry { skin::CORAL_LIT } else if typing { frame } else { INK };
        skin::slab(pen, line.expand(d), frame, INK, frame);
        pen.plate(line.shrink(d), 0.0, fill, egui::Stroke::NONE);
        let mut font = if r.big_letters { skin::head(pen.painter) } else { skin::big(pen.painter) };
        if pen.painter.layout_no_wrap(typed.clone(), font.clone(), letters).size().x > line.width() - 60.0 {
            font = skin::body(pen.painter);
        }
        let x = line.left() + 30.0;
        let faded = if inside_out { SOFT } else { Color32::from_rgb(122, 88, 118) };
        if typed.is_empty() {
            pen.text(pos2(x + 14.0, line.center().y), Align2::LEFT_CENTER, &hint, skin::body(pen.painter), faded);
        } else {
            pen.text(pos2(x, line.center().y), Align2::LEFT_CENTER, &typed, font.clone(), letters);
        }
        let before: String = typed.chars().take(caret).collect();
        let at = x + pen.painter.layout_no_wrap(before, font.clone(), letters).size().x;
        if !matches!(phase, Phase::Asking(_)) && (idle % 1.0) < 0.55 {
            pen.painter.rect_filled(Rect::from_center_size(pos2(at + d, line.center().y), vec2(d * 1.5, field - 32.0)), 0.0, letters);
        }
    });
    let label = p.t("hint.send");
    let at = Rect::from_min_size(pos2(r.column.right() - send, y), vec2(send, field));
    let over = p.ui.input(|i| i.pointer.hover_pos()).is_some_and(|m| at.contains(m));
    // While the game asks what was meant there is nothing to send.
    let sent = !matches!(phase, Phase::Asking(_)) && p.at(at, |p| {
        p.tip(if over { label } else { String::new() }).item("send", at.size(), |pen, rect, st| {
            skin::slab(pen, rect, skin::CORAL, INK, skin::CORAL_LIT);
            if st.device != Device::Keyboard {
                skin::aim(pen, rect, st);
            }
            let d = skin::dot(pen.painter);
            pen.icon(rect.shrink(24.0), PAPER, |q, b, c| {
                // A shovel stuck in the ground: an arrow that points down.
                q.rect_filled(Rect::from_center_size(b.center() - vec2(0.0, d * 3.0), vec2(d * 3.0, d * 8.0)), 0.0, c);
                for k in 0..5 {
                    q.rect_filled(Rect::from_center_size(b.center() + vec2(0.0, d * (1.5 + k as f32)), vec2(d * (11 - k * 2) as f32, d)), 0.0, c);
                }
            });
        })
    });
    y += field + gap;

    // The fuse.
    p.draw("fuse", true, |pen| {
        let d = skin::dot(pen.painter);
        let long = if gamepad || r.big_letters { wide } else { wide - 90.0 };
        let track = Rect::from_min_size(pos2(r.column.left(), y), vec2(long, d * 5.0));
        pen.painter.rect_filled(track.expand(d), 0.0, INK);
        let k = ready.map_or(fraction, |v| v) * fuse;
        let end = track.left() + track.width() * k;
        let rope = if hurry { skin::CORAL_LIT } else { Color32::from_rgb(222, 178, 112) };
        let mut x = track.left();
        while x < end {
            let bit = Rect::from_min_max(pos2(x, track.top()), pos2((x + d * 3.0).min(end), track.bottom()));
            pen.painter.rect_filled(bit, 0.0, rope);
            pen.painter.rect_filled(Rect::from_min_max(pos2(bit.right() - d, track.top() + d), pos2(bit.right(), track.bottom())), 0.0, Color32::from_rgb(138, 90, 62));
            x += d * 4.0;
        }
        if typing && !endless {
            let beat = if (w.scene.time * 14.0) as i32 % 2 == 0 { 1.0 } else { 1.35 };
            for (size, c) in [(9.0, skin::CORAL), (6.0, SUN), (3.0, Color32::WHITE)] {
                pen.painter.rect_filled(Rect::from_center_size(pos2(end, track.center().y), vec2(size, size) * d * beat), 0.0, c);
            }
        }
        if hurry && long < wide {
            pen.text(pos2(track.right() + 56.0, track.center().y), Align2::CENTER_CENTER, format!("{:.0}", left.ceil()), skin::big(pen.painter), Color32::WHITE);
        }
    });
    y += if r.big_letters { 32.0 } else { 50.0 };

    if let Phase::Asking(_) = phase {
        choices(p, w, r, y);
        return;
    }
    if let Some((why, age)) = w.refused.clone().filter(|(_, age)| *age < 4.0) {
        let _ = age;
        p.draw("refused", false, |pen| {
            let f = skin::small(pen.painter);
            let size = pen.painter.layout(why.clone(), f.clone(), PAPER, wide - 80.0).size();
            let plate = Rect::from_center_size(pos2(r.column.center().x, y + size.y / 2.0 + 10.0), size + vec2(48.0, 20.0));
            skin::slab(pen, plate, skin::WINE, INK, skin::CORAL_LIT);
            centered(pen, &why, f, Color32::WHITE, plate.center().x, plate.top() + 10.0, wide - 80.0);
            y = plate.bottom() + 18.0;
        });
    } else if ready.is_some() {
        let (key, text) = (p.kit.input.prompt(Action::Confirm), p.t("start.hint"));
        p.draw("start", false, |pen| hint_line(pen, pos2(r.column.center().x, y + 24.0), &key.name, &text));
        y += 66.0;
    } else if endless {
        let text = p.t("clock.off");
        p.draw("endless", false, |pen| hint_line(pen, pos2(r.column.center().x, y + 24.0), "∞", &text));
        y += 66.0;
    } else if gamepad {
        y += 6.0;
    }
    if gamepad {
        keys(p, w, r, y);
    } else if p.kit.focus() != Some("send") && !on_pause(p, r) {
        // With a keyboard in the hands only the field matters: Esc is what pauses.
        p.kit.set_focus("send");
    }
    if sent {
        dig_or_start(w);
    }
}

/// The mouse is over the pause: the only moment when the focus leaves the answer.
fn on_pause(p: &Page, r: &Room) -> bool {
    p.kit.device() == Device::Mouse && p.ui.input(|i| i.pointer.hover_pos()).is_some_and(|at| pause_place(r).contains(at))
}

fn pause_place(r: &Room) -> Rect {
    Rect::from_min_size(r.all.min + vec2(24.0, 22.0), vec2(64.0, 64.0))
}

fn hint_line(pen: &mut Pen, at: egui::Pos2, key: &str, text: &str) {
    let f = skin::small(pen.painter);
    let width = |t: &str| pen.painter.layout_no_wrap(t.to_owned(), f.clone(), PAPER).size().x;
    let (a, b) = (if key == "∞" { 0.0 } else { width(key) + 20.0 }, width(text));
    let all = Rect::from_center_size(at, vec2(a + b + 36.0, 46.0));
    pen.plate(all, 0.0, INK, egui::Stroke::NONE);
    if a > 0.0 {
        let k = Rect::from_min_size(all.min + vec2(8.0, 6.0), vec2(a, 34.0));
        pen.painter.rect_filled(k, 0.0, PAPER);
        pen.text(k.center(), Align2::CENTER_CENTER, key, f.clone(), INK);
    }
    pen.text(pos2(all.right() - 14.0, at.y), Align2::RIGHT_CENTER, text, f, PAPER);
}

fn dig_or_start(w: &mut World) {
    let e = w.session.as_mut().map(|s| s.start_now());
    if let Some(e @ cafundo_core::session::Event::Started) = e {
        w.react(e);
    } else {
        w.submit();
    }
}

/// The keyboard writes at any moment, no matter which piece has the focus.
fn listen(p: &mut Page, w: &mut World, phase: &Phase) {
    let (events, dt) = p.ui.input(|i| (i.events.clone(), i.stable_dt.min(0.1)));
    if let Phase::Asking(list) = phase {
        for (n, key) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5].into_iter().enumerate() {
            if n <= list.len() && p.ui.input(|i| i.key_pressed(key)) {
                w.choose((n < list.len()).then_some(n));
                return;
            }
        }
        return;
    }
    let before = w.field.text.clone();
    if w.field.read(&events, dt) && w.field.text != before {
        w.sounds.push(Fx::Key);
        p.kit.set_focus("send");
        // Whoever starts to write has already read the question.
        if let Some(e) = w.session.as_mut().map(|s| s.start_now()) {
            w.react(e);
        }
    }
    let enter = events.iter().any(|e| matches!(e, egui::Event::Key { key: Key::Enter, pressed: true, repeat: false, .. }));
    if enter && (matches!(phase, Phase::Preview(_)) || !w.field.text.is_empty()) {
        p.kit.input.consume();
        dig_or_start(w);
    }
}

fn choices(p: &mut Page, w: &mut World, r: &Room, mut y: f32) {
    let names: Vec<String> = w.session.as_ref().map(|s| s.choices(&w.bank).into_iter().map(str::to_owned).collect()).unwrap_or_default();
    let (title, none) = (p.t("asking"), p.t("asking.none"));
    p.draw("asking", false, |pen| {
        let f = skin::body(pen.painter);
        let g = pen.painter.layout_no_wrap(title.clone(), f.clone(), PAPER).size();
        let plate = Rect::from_center_size(pos2(r.column.center().x, y + g.y / 2.0 + 4.0), g + vec2(48.0, 8.0));
        skin::slab(pen, plate, INK, SUN, INK);
        pen.text(plate.center(), Align2::CENTER_CENTER, &title, f, PAPER);
        y = plate.bottom() + 22.0;
    });
    let gap = 24.0;
    let per_row = if r.column.width() < 1000.0 { 1 } else { names.len().clamp(1, 3) };
    let wide = ((r.column.width() - gap * (per_row - 1) as f32) / per_row as f32).min(620.0);
    let left = r.column.center().x - (wide * per_row as f32 + gap * (per_row - 1) as f32) / 2.0;
    let mut picked = None;
    for (n, name) in names.iter().enumerate() {
        let at = Rect::from_min_size(pos2(left + (n % per_row) as f32 * (wide + gap), y + (n / per_row) as f32 * 78.0), vec2(wide, 64.0));
        if p.at(at, |p| p.width(wide).button(&format!("choice{n}"), &format!("{}  {name}", n + 1))) {
            picked = Some(Some(n));
        }
    }
    y += names.len().div_ceil(per_row) as f32 * 78.0;
    let at = Rect::from_center_size(pos2(r.column.center().x, y + 32.0), vec2(420.0, 60.0));
    if p.at(at, |p| p.width(420.0).button("choice.none", &format!("{}  {none}", names.len() + 1))) {
        picked = Some(None);
    }
    if !p.kit.focus().is_some_and(|f| f.starts_with("choice")) && !on_pause(p, r) {
        p.kit.set_focus("choice0");
    }
    if let Some(n) = picked {
        w.choose(n);
        p.kit.set_focus("send");
    }
}

/// Letters on the screen, for who plays with a controller.
fn keys(p: &mut Page, w: &mut World, r: &Room, y: f32) {
    const ROWS_OF: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjklç", "zxcvbnmãé-"];
    let gap = 8.0;
    let high = ((r.all.bottom() - y - 16.0) / 5.0 - gap).clamp(34.0, 66.0);
    let wide = ((r.column.width() - gap * 9.0) / 10.0).min(110.0);
    let left = r.column.center().x - (wide * 10.0 + gap * 9.0) / 2.0;
    let mut typed: Option<String> = None;
    for (n, row) in ROWS_OF.iter().enumerate() {
        for (k, c) in row.chars().enumerate() {
            let at = Rect::from_min_size(pos2(left + k as f32 * (wide + gap), y + n as f32 * (high + gap)), vec2(wide, high));
            if p.at(at, |p| p.width(wide).height(high).button(&format!("key.{c}"), &c.to_string())) {
                typed = Some(c.to_string());
            }
        }
    }
    let last = y + 4.0 * (high + gap);
    let third = (wide * 10.0 + gap * 9.0 - gap * 2.0) / 3.0;
    for (n, id) in ["pad.delete", "pad.space", "pad.send"].into_iter().enumerate() {
        let label = p.t(id);
        let at = Rect::from_min_size(pos2(left + n as f32 * (third + gap), last), vec2(third, high));
        if p.at(at, |p| p.width(third).height(high).button(id, &label)) {
            match n {
                0 => {
                    w.field.delete();
                }
                1 => typed = Some(" ".into()),
                _ => dig_or_start(w),
            }
        }
    }
    if let Some(t) = typed {
        if let Some(e) = w.session.as_mut().map(|s| s.start_now()) {
            w.react(e);
        }
        w.field.insert(&t);
    }
    // Whoever has just taken the controller starts on the letters.
    let first = !p.kit.items().iter().any(|i| i.id == "key.g");
    if first || !p.kit.focus().is_some_and(|f| f.starts_with("key") || f.starts_with("pad") || f == "pause" || f == "send") {
        p.kit.set_focus("key.g");
    }
}

/// What the answer was worth, told by the object found.
fn reveal(p: &mut Page, w: &mut World, r: &Room) {
    let Some(t) = w.landed else {
        // Still digging: only the answer goes along, so that nothing gives the end away.
        let name = w.session.as_ref().and_then(|s| s.play.rounds[s.at].given.as_ref()).map(|g| g.name.clone()).unwrap_or_default();
        p.draw("digging", false, |pen| {
            let f = fitted(pen, &name, r.column.width() - 80.0, 1, true);
            let size = pen.painter.layout_no_wrap(name.clone(), f.clone(), PAPER).size();
            let y = if r.big_letters { r.all.center().y } else { r.all.top() + EYE * r.a };
            let plate = Rect::from_center_size(pos2(r.column.center().x, y), size + vec2(72.0, 24.0));
            let c = ink(w.scene.inside_out);
            skin::slab(pen, plate, c.fill, INK, c.lit);
            pen.text(plate.center(), Align2::CENTER_CENTER, &name, f, c.text);
        });
        if p.kit.input.pressed(Action::Confirm) || p.ui.input(|i| i.pointer.any_click()) {
            p.kit.input.consume();
            w.scene.skip();
        }
        return;
    };
    let Some(s) = &w.session else { return };
    let round = s.play.rounds[s.at].clone();
    let inside_out = s.play.inside_out;
    let last = s.play.done();
    let c = ink(inside_out);
    let question = s.question(&w.bank);
    let what = round.given.as_ref().and_then(|g| question.and_then(|q| q.answers.iter().find(|a| a.name == g.name)).map(|a| a.what.clone())).unwrap_or_default();
    let (title, step, line) = match &round.given {
        Some(g) => {
            let step = tier_art(g.points, inside_out, g.tier == Tier::Trap && !inside_out);
            let title = p.t(&if inside_out { format!("rev.{step}") } else { format!("tier.{}", g.tier.points()) });
            let line = match (g.place, inside_out) {
                (0, _) if g.of == 0 => p.t("place.own"),
                (0, _) => p.t("place.word"),
                (1, true) => p.t("place.first"),
                (n, true) => p.kit.texts.fill("place", &[&n.to_string(), &g.of.to_string()]),
                _ => p.t(&format!("tier.{}.what", g.tier.points())),
            };
            (title, Some(step), line)
        }
        None => (p.t("timeout"), None, p.t("timeout.body")),
    };
    // In the hole with no bottom what matters is the light that is left.
    let line = if s.play.is_endless() {
        match (s.play.lamps_after(s.at), s.play.lamps()) {
            (_, 0) => p.t("lamps.none"),
            (a, 1) if a > 1 => p.t("lamps.one"),
            (a, b) if b < a => p.kit.texts.fill("lamps.left", &[&b.to_string()]),
            (a, b) if b > a => p.t("lamps.more"),
            _ => line,
        }
    } else {
        line
    };
    let wide = r.column.width();
    let button = if r.big_letters { 84.0 } else { 100.0 };
    let mut under = 0.0;
    let top = r.all.top() + if r.big_letters { if inside_out { 130.0 } else { 90.0 } } else if inside_out { 236.0 } else { 176.0 };
    p.draw("reveal", false, |pen| {
        let q = pen.painter;
        let k = if r.big_letters { 1.5 } else { 4.0 };
        let side = if r.big_letters { 180.0 } else { 440.0 };
        let text_wide = wide - side - 40.0;
        let name = round.given.as_ref().map_or(String::new(), |g| g.name.clone());
        let (huge, small) = (if r.big_letters { skin::head(q) } else { skin::big(q) }, skin::small(q));
        let high = |t: &str, f: &FontId| if t.is_empty() { 0.0 } else { q.layout(t.to_owned(), f.clone(), PAPER, text_wide).size().y + 8.0 };
        let named = fitted(pen, &name, text_wide, 1, !r.big_letters);
        let points_high = if r.big_letters { 50.0 } else { 110.0 };
        let fixed = high(&title, &huge) + points_high + high(&name, &named) + high(&what, &small) + if r.big_letters { 30.0 } else { 56.0 };
        // When everything does not fit above the button, the joke is what goes.
        let line = if fixed + high(&line, &small) > r.all.bottom() - button - 30.0 - top { String::new() } else { line.clone() };
        let tall = (fixed + high(&line, &small)).max(if r.big_letters { 180.0 } else { 430.0 });
        let plate = Rect::from_min_size(pos2(r.column.left(), top), vec2(wide, tall));
        skin::slab(pen, plate, c.fill, INK, c.lit);
        let color = step.map_or(skin::CORAL_LIT, |n| TIER_COLORS[n]);
        // The object drops into its place and bounces once.
        let pop = if w.scene.calm { 0.0 } else { (1.0 - (t / 0.22).min(1.0)).powi(2) * 90.0 - ((t - 0.22).clamp(0.0, 0.16) / 0.16 * std::f32::consts::PI).sin() * 14.0 };
        let middle = pos2(plate.left() + side / 2.0, plate.center().y);
        let hole = Rect::from_center_size(middle, vec2(side - 50.0, (tall - 50.0).min(side - 50.0)));
        pen.plate(hole, 0.0, INK, egui::Stroke::new(skin::dot(pen.painter), color));
        art(pen, w, &step.map_or("bolota_dizzy_big".to_owned(), |n| format!("{}_big", piece(n, inside_out))), middle - vec2(0.0, pop), if step.is_some() { k } else { k * 0.75 });
        let x = plate.left() + side + 10.0;
        let mut y = plate.top() + if r.big_letters { 10.0 } else { 22.0 };
        let title_color = if inside_out { skin::WINE } else { color };
        let mut put = |pen: &mut Pen, text: &str, f: FontId, c: Color32| {
            if !text.is_empty() {
                y = pen.wrapped(Rect::from_min_size(pos2(x, y), vec2(text_wide, 400.0)), text, f, c).bottom() + 8.0;
            }
        };
        put(pen, &title, huge, title_color);
        let points = format!("+{}", round.points());
        if r.big_letters { put(pen, &points, skin::head(pen.painter), c.text) } else { put(pen, &points, skin::huge(pen.painter, 100.0), c.text) }
        put(pen, &name, named, c.text);
        put(pen, &line, small.clone(), c.soft);
        put(pen, &what, small, c.text);
        under = plate.bottom() + if r.big_letters { 12.0 } else { 30.0 };
    });
    let label = p.t(if last { "finish" } else { "next" });
    let long = if last { 640.0 } else { 420.0 };
    let at = Rect::from_min_size(pos2(r.column.center().x - long / 2.0, under.min(r.all.bottom() - button - 14.0)), vec2(long, button));
    if p.at(at, |p| p.width(long).height(button).button("next", &skin::main(&label))) {
        w.next(p.kit);
        return;
    }
    if !on_pause(p, r) {
        p.kit.set_focus("next");
    }
}

pub const TIER_BIG: [&str; 6] = ["tier_10_big", "tier_30_big", "tier_60_big", "tier_85_big", "tier_100_big", "tier_15_big"];
const _: () = assert!(TIER_BIG.len() == TIER_ART.len());

/// Bolota's line, over the helmet.
fn speech(p: &mut Page, w: &World, r: &Room) {
    if w.say.text.is_empty() || w.landed.is_none() {
        return;
    }
    let text = w.say.text.clone();
    p.draw("speech", false, |pen| {
        let x = r.all.left() + w.scene.column() * r.a;
        let edge = r.column.left() - 18.0;
        let wide = (edge - r.all.left() - 24.0).min(540.0);
        let f = skin::small(pen.painter);
        let size = pen.painter.layout(text.clone(), f.clone(), INK, wide - 40.0).size();
        let foot = r.all.top() + (EYE - 58.0) * r.a;
        let plate = Rect::from_min_size(pos2((x - size.x / 2.0 - 20.0).min(edge - size.x - 40.0).max(r.all.left() + 14.0), foot - size.y - 24.0), size + vec2(40.0, 24.0));
        skin::slab(pen, plate, PAPER, INK, Color32::WHITE);
        let d = skin::dot(pen.painter);
        for k in 0..4 {
            pen.painter.rect_filled(Rect::from_center_size(pos2(x, plate.bottom() + d * (k as f32 + 0.5)), vec2(d * (7 - k * 2) as f32, d)), 0.0, PAPER);
        }
        pen.wrapped(plate.shrink2(vec2(20.0, 12.0)), &text, f, INK);
    });
}
