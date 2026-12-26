//! The look of Cafundó: slabs with stepped corners, pixel letters and one hot colour. Nothing here is shared with
//! another game.

use std::cell::RefCell;
use std::sync::Arc;

use egui::{Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Rect, Vec2, pos2, vec2};
use game_ui_kit::{Cue, Part, Pen, Skin, State, ToastKind};

use crate::sound::Fx;

pub const INK: Color32 = Color32::from_rgb(36, 16, 51);
pub const PLUM: Color32 = Color32::from_rgb(52, 22, 58);
pub const PLUM_LIT: Color32 = Color32::from_rgb(116, 62, 112);
pub const PLUM_HOT: Color32 = Color32::from_rgb(92, 42, 98);
pub const PAPER: Color32 = Color32::from_rgb(255, 244, 220);
pub const SOFT: Color32 = Color32::from_rgb(214, 186, 222);
pub const CORAL: Color32 = Color32::from_rgb(214, 62, 46);
pub const CORAL_LIT: Color32 = Color32::from_rgb(255, 150, 120);
pub const FOCUS: Color32 = Color32::from_rgb(47, 211, 181);
pub const SUN: Color32 = Color32::from_rgb(255, 207, 63);
pub const WINE: Color32 = Color32::from_rgb(158, 34, 48);
pub const DUSK: Color32 = Color32::from_rgb(104, 62, 104);
pub const OFF: Color32 = Color32::from_rgb(66, 44, 70);

thread_local! {
    /// Sounds of the pieces in this frame, collected by the game.
    pub static CUES: RefCell<Vec<Fx>> = const { RefCell::new(vec![]) };
}

pub fn fonts() -> FontDefinitions {
    let mut f = FontDefinitions::empty();
    let files: [(&str, &[u8]); 3] = [
        ("j10", include_bytes!("../../../../assets/fonts/Jersey10-Regular.ttf")),
        ("j15", include_bytes!("../../../../assets/fonts/Jersey15-Regular.ttf")),
        ("j25", include_bytes!("../../../../assets/fonts/Jersey25-Regular.ttf")),
    ];
    for (name, bytes) in files {
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        f.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
    f.families.insert(FontFamily::Proportional, vec!["j15".into()]);
    f.families.insert(FontFamily::Monospace, vec!["j15".into()]);
    f
}

/// Letters whose squares fall exactly on the pixels of the screen, close to `size` and never smaller than asked by
/// more than a hair.
fn fit(name: &'static str, grid: f32, size: f32, p: &Painter) -> FontId {
    let ppp = p.pixels_per_point();
    let square = (size * ppp / grid - 0.12).round().max(1.0);
    FontId::new(square * grid / ppp, FontFamily::Name(name.into()))
}

/// 30 is the smallest text of the game: 20 pixels from the top of the h to the foot of the g.
pub fn small(p: &Painter) -> FontId {
    fit("j15", 15.0, 30.0, p)
}

pub fn body(p: &Painter) -> FontId {
    fit("j15", 15.0, 45.0, p)
}

pub fn head(p: &Painter) -> FontId {
    fit("j25", 25.0, 50.0, p)
}

pub fn big(p: &Painter) -> FontId {
    fit("j25", 25.0, 75.0, p)
}

pub fn huge(p: &Painter, size: f32) -> FontId {
    fit("j25", 25.0, size, p)
}

/// Side of a pixel of the drawings, in units, snapped to the screen.
pub fn dot(p: &Painter) -> f32 {
    let ppp = p.pixels_per_point();
    (3.0 * ppp).round().max(1.0) / ppp
}

/// A slab with stepped corners: outline, body, a lit edge on top and a heavy foot.
pub fn slab(pen: &mut Pen, rect: Rect, fill: Color32, line: Color32, lit: Color32) {
    let d = dot(pen.painter);
    let paint = |r: Rect, c: Color32| {
        for (x, y) in [(2.0, 0.0), (1.0, 1.0), (0.0, 2.0)] {
            pen.painter.rect_filled(r.shrink2(vec2(x * d, y * d)), 0.0, c);
        }
    };
    paint(Rect::from_min_max(rect.min - vec2(d, d), rect.max + vec2(d, d * 2.0)), line);
    paint(rect, fill);
    pen.painter.rect_filled(Rect::from_min_max(rect.min + vec2(d * 2.0, 0.0), pos2(rect.right() - d * 2.0, rect.top() + d * 0.67)), 0.0, lit);
}

/// The frame of what has the focus: a border of the hot colour and two arrows that point at it.
pub fn aim(pen: &Pen, rect: Rect, st: &State) {
    if st.focus <= 0.01 {
        return;
    }
    let d = dot(pen.painter);
    let c = FOCUS.gamma_multiply(st.focus);
    for r in [
        Rect::from_min_max(pos2(rect.left() + d, rect.top() - d * 2.0), pos2(rect.right() - d, rect.top() - d)),
        Rect::from_min_max(pos2(rect.left() + d, rect.bottom() + d * 2.0), pos2(rect.right() - d, rect.bottom() + d * 3.0)),
        Rect::from_min_max(pos2(rect.left() - d * 2.0, rect.top() + d), pos2(rect.left() - d, rect.bottom())),
        Rect::from_min_max(pos2(rect.right() + d, rect.top() + d), pos2(rect.right() + d * 2.0, rect.bottom())),
    ] {
        pen.painter.rect_filled(r, 0.0, c);
    }
    let swing = if (st.time * 2.5) as i64 % 2 == 0 { 0.0 } else { d };
    arrow(pen.painter, pos2(rect.left() - d * 3.0 - swing, rect.center().y), d, true, c);
}

pub fn arrow(p: &Painter, tip: egui::Pos2, d: f32, right: bool, c: Color32) {
    for k in 0..4 {
        let (k, side) = (k as f32, if right { -1.0 } else { 1.0 });
        let x = tip.x + side * (k + 0.5) * d;
        p.rect_filled(Rect::from_center_size(pos2(x, tip.y), vec2(d, (k * 2.0 + 1.0) * d)), 0.0, c);
    }
}

pub struct Look;

impl Default for Look {
    fn default() -> Self {
        Look
    }
}

fn width(p: &Painter, text: &str, font: FontId) -> f32 {
    p.layout_no_wrap(text.to_owned(), font, PAPER).size().x
}

/// Main action of a screen: the kit has one kind of button, so the name in the text says which it is.
const MAIN: char = '\u{2060}';

pub fn main(label: &str) -> String {
    format!("{MAIN}{label}")
}

impl Skin for Look {
    fn size(&self, p: &Painter, part: &Part, room: f32) -> Vec2 {
        match part {
            Part::Button { label } if label.starts_with(MAIN) => vec2(width(p, &label[MAIN.len_utf8()..], big(p)) + 84.0, 100.0),
            Part::Button { label } => vec2(width(p, label, body(p)) + 48.0, 60.0),
            Part::HoldButton { label, .. } => vec2(width(p, label, body(p)) + 60.0, 60.0),
            Part::Tab { label, .. } => vec2(width(p, label, body(p)) + 44.0, 58.0),
            Part::Hint { prompt, label } => vec2(width(p, label, small(p)) + width(p, &prompt.name, small(p)) + 40.0, 44.0),
            Part::Tip { text, .. } => p.layout((*text).to_owned(), small(p), PAPER, room.min(620.0) - 32.0).size() + vec2(32.0, 20.0),
            Part::Toast { text, .. } => vec2(width(p, text, small(p)) + 56.0, 54.0),
            Part::DialogPanel { body: b, .. } => {
                let w = room.min(860.0);
                vec2(w, p.layout((*b).to_owned(), small(p), PAPER, w - 64.0).size().y + 210.0)
            }
            Part::ScrollBar { .. } => vec2(14.0, 0.0),
            Part::Shade => Vec2::ZERO,
            Part::Status { text } => p.layout((*text).to_owned(), small(p), PAPER, room - 40.0).size() + vec2(40.0, 40.0),
            Part::Slider { .. } | Part::Toggle { .. } | Part::Choice { .. } | Part::KeyBind { .. } => vec2(room.min(1240.0), 64.0),
        }
    }

    fn paint(&mut self, pen: &mut Pen, rect: Rect, part: &Part, st: &State) {
        let p = pen.painter;
        let d = dot(p);
        let sunk = rect.translate(vec2(0.0, (st.press * 2.0).round() * d * 0.5));
        let (left, right) = (pos2(rect.left() + 24.0, rect.center().y), pos2(rect.right() - 24.0, rect.center().y));
        let ink = if st.disabled { Color32::from_rgb(168, 140, 172) } else { PAPER };
        let row = |pen: &mut Pen, label: &str| {
            slab(pen, rect, if st.focused { PLUM_HOT } else { PLUM }, INK, PLUM_LIT);
            aim(pen, rect, st);
            pen.text(left, Align2::LEFT_CENTER, label, small(p), ink);
        };
        match part {
            Part::Button { label } => {
                let hot = label.starts_with(MAIN);
                let text = label.trim_start_matches(MAIN);
                let (fill, lit) = if st.disabled { (OFF, OFF) } else if hot { (CORAL, CORAL_LIT) } else if st.focused { (PLUM_HOT, SOFT) } else { (PLUM, PLUM_LIT) };
                slab(pen, sunk, fill, INK, lit);
                aim(pen, sunk, st);
                pen.text(sunk.center(), Align2::CENTER_CENTER, if st.loading { "..." } else { text }, if hot { big(p) } else { body(p) }, ink);
            }
            Part::HoldButton { label, progress, .. } => {
                slab(pen, sunk, PLUM, INK, PLUM_LIT);
                p.rect_filled(Rect::from_min_size(sunk.min, vec2(sunk.width() * progress, sunk.height())), 0.0, CORAL);
                aim(pen, sunk, st);
                pen.text(sunk.center(), Align2::CENTER_CENTER, label, body(p), ink);
            }
            Part::Tab { label, selected } => {
                let (fill, c) = if *selected { (PAPER, INK) } else { (PLUM, PAPER) };
                slab(pen, rect, fill, INK, if *selected { Color32::WHITE } else { PLUM_LIT });
                pen.text(rect.center(), Align2::CENTER_CENTER, label, body(p), c);
            }
            Part::Slider { label, fraction, value } => {
                row(pen, label);
                let t = game_slider(rect);
                p.rect_filled(t.expand(d), 0.0, INK);
                p.rect_filled(t, 0.0, Color32::from_rgb(150, 98, 60));
                p.rect_filled(Rect::from_min_size(t.min, vec2(t.width() * fraction, t.height())), 0.0, SUN);
                let x = t.left() + t.width() * fraction;
                p.rect_filled(Rect::from_center_size(pos2(x, t.center().y), vec2(d * 5.0, d * 10.0)), 0.0, INK);
                p.rect_filled(Rect::from_center_size(pos2(x, t.center().y), vec2(d * 3.0, d * 8.0)), 0.0, PAPER);
                pen.text(right, Align2::RIGHT_CENTER, value, small(p), ink);
            }
            Part::Toggle { label, on } => {
                row(pen, label);
                let b = Rect::from_center_size(pos2(rect.right() - 60.0, rect.center().y), vec2(d * 22.0, d * 11.0));
                p.rect_filled(b.expand(d), 0.0, INK);
                p.rect_filled(b, 0.0, if *on { FOCUS } else { OFF });
                let x = if *on { b.right() - d * 6.0 } else { b.left() + d * 6.0 };
                p.rect_filled(Rect::from_center_size(pos2(x, b.center().y), vec2(d * 9.0, d * 9.0)), 0.0, PAPER);
                let text = if *on { "sim" } else { "não" };
                pen.text(pos2(b.left() - 20.0, rect.center().y), Align2::RIGHT_CENTER, text, small(p), ink);
            }
            Part::Choice { label, value, .. } => {
                row(pen, label);
                let t = game_slider(rect);
                let (a, b) = (t.left(), rect.right() - 30.0);
                arrow(p, pos2(a, rect.center().y), d, false, if st.focused { FOCUS } else { SOFT });
                arrow(p, pos2(b, rect.center().y), d, true, if st.focused { FOCUS } else { SOFT });
                pen.text(pos2((a + b) / 2.0, rect.center().y), Align2::CENTER_CENTER, value, small(p), ink);
            }
            Part::KeyBind { label, binding, listening } => {
                row(pen, label);
                pen.text(right, Align2::RIGHT_CENTER, if *listening { "..." } else { &binding.name }, small(p), ink);
            }
            Part::Hint { prompt, label } => {
                let key = width(p, &prompt.name, small(p)) + 20.0;
                let k = Rect::from_min_size(rect.min + vec2(2.0, 3.0), vec2(key, rect.height() - 8.0));
                p.rect_filled(rect.expand2(vec2(6.0, 0.0)), 0.0, PLUM);
                p.rect_filled(k, 0.0, PAPER);
                p.rect_filled(Rect::from_min_max(pos2(k.left(), k.bottom() - d), k.max), 0.0, SOFT);
                pen.text(k.center(), Align2::CENTER_CENTER, &prompt.name, small(p), INK);
                pen.text(pos2(k.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, label, small(p), PAPER);
            }
            Part::Tip { text, reason } => {
                slab(pen, rect, INK, if *reason { SUN } else { FOCUS }, INK);
                pen.wrapped(rect.shrink2(vec2(16.0, 8.0)), text, small(p), PAPER);
            }
            Part::Toast { text, kind, age, left } => {
                let k = (age / 0.15).min(left / 0.1).clamp(0.0, 1.0);
                let r = rect.translate(vec2(0.0, (1.0 - k) * -rect.height()) + vec2(0.0, 14.0));
                let line = match kind {
                    ToastKind::Info => FOCUS,
                    ToastKind::Good => SUN,
                    ToastKind::Bad => CORAL_LIT,
                };
                slab(pen, r, INK, line, INK);
                pen.text(r.center(), Align2::CENTER_CENTER, text, small(p), PAPER);
            }
            Part::Shade => {
                p.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(20, 8, 30, 205));
            }
            Part::DialogPanel { title, body: text } => {
                slab(pen, rect, PLUM, INK, PLUM_LIT);
                pen.text(rect.min + vec2(32.0, 26.0), Align2::LEFT_TOP, title, head(p), PAPER);
                pen.wrapped(Rect::from_min_max(rect.min + vec2(32.0, 96.0), rect.max - vec2(32.0, 90.0)), text, small(p), PAPER);
            }
            Part::ScrollBar { start, end } => {
                p.rect_filled(rect, 0.0, INK);
                let (a, b) = (rect.top() + rect.height() * start, rect.top() + rect.height() * end);
                p.rect_filled(Rect::from_min_max(pos2(rect.left() + d * 0.67, a), pos2(rect.right() - d * 0.67, b)), 0.0, SOFT);
            }
            Part::Status { text } => {
                slab(pen, rect, PLUM, INK, PLUM_LIT);
                pen.wrapped(rect.shrink(20.0), text, small(p), if st.error { SUN } else { PAPER });
            }
        }
    }

    fn sound(&mut self, cue: Cue) {
        let fx = match cue {
            Cue::Move => Fx::Move,
            Cue::Confirm => Fx::Confirm,
            Cue::Back => Fx::Back,
            Cue::Change => Fx::Change,
            Cue::Denied => Fx::Denied,
            Cue::Notice => Fx::Notice,
        };
        CUES.with(|c| c.borrow_mut().push(fx));
    }
}

/// Same place the kit uses for the mouse.
fn game_slider(rect: Rect) -> Rect {
    Rect::from_min_max(pos2(rect.left() + rect.width() * 0.45, rect.center().y - 6.0), pos2(rect.right() - rect.width() * 0.17, rect.center().y + 6.0))
}
