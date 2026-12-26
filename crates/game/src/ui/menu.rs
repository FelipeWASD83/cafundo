//! First screen: a cut in the yard. The day's hole is the big chamber, the other modes are the ones around it.

use cafundo_core::bank::GENERAL;
use cafundo_core::save::{Match, Mode};
use egui::{Align2, Pos2, Rect, pos2, vec2};
use game_ui_kit::Page;

use super::skin::{self, FOCUS, INK, PAPER, SOFT, SUN};
use super::{art, piece, tier_art};
use crate::game::World;
use crate::scene::{Hole, ROWS};

/// Places in pixels of the drawing.
struct Plan {
    daily: Hole,
    modes: [Hole; 4],
    /// The packs in sight, and the finds at the end of the row.
    packs: Vec<Hole>,
    title: (f32, f32, f32),
}

fn plan(w: f32, packs: usize, scale: f32) -> Plan {
    let hole = |x: f32, y: f32, w: f32, h: f32| Hole { x, y, w, h };
    let n = packs.max(1) as f32;
    let edge = if w > 760.0 { 66.0 } else { 14.0 };
    let gap = 12.0;
    if scale <= 1.3 {
        let main = if w > 760.0 { 312.0 } else { 256.0 };
        let left = (w - main) / 2.0;
        let side = left - gap * 1.4 - edge;
        let far = left + main + gap * 1.4;
        let each = (w - edge * 2.0 - gap * (n - 1.0)) / n;
        Plan {
            daily: hole(left, 146.0, main, 128.0),
            modes: [hole(edge, 146.0, side, 58.0), hole(far, 146.0, side, 58.0), hole(edge, 216.0, side, 58.0), hole(far, 216.0, side, 58.0)],
            packs: (0..packs).map(|k| hole(edge + k as f32 * (each + gap), 290.0, each, 58.0)).collect(),
            title: (w / 2.0, 62.0, 225.0),
        }
    } else {
        // Big letters: the chambers take the screen and the title gives way.
        let (edge, gap) = (8.0, 8.0);
        let wide = w - edge * 2.0;
        let four = (wide - gap * 3.0) / 4.0;
        let each = (wide - gap * (n - 1.0)) / n;
        Plan {
            daily: hole(edge, 78.0, wide, 104.0),
            modes: std::array::from_fn(|k| hole(edge + k as f32 * (four + gap), 192.0, four, 76.0)),
            packs: (0..packs).map(|k| hole(edge + k as f32 * (each + gap), 278.0, each, 74.0)).collect(),
            title: (w / 2.0, 36.0, 100.0),
        }
    }
}

/// How many packs fit in the row; the others wait behind "Mais pacotes".
pub const ROW: usize = 4;

pub fn draw(p: &mut Page, w: &mut World) {
    let all = p.ui.max_rect();
    let a = all.height() / ROWS as f32;
    let scale = w.save.options.scale;
    let ids: Vec<(String, String, usize, usize)> = w
        .bank
        .packs
        .iter()
        .filter(|k| k.info.id != GENERAL)
        .map(|k| (k.info.id.clone(), k.info.name.clone(), k.questions.iter().filter(|q| w.save.seen.contains(&q.id)).count(), k.questions.len()))
        .collect();
    let shown = if ids.len() > ROW { ROW } else { ids.len() };
    let plan = plan(all.width() / a, shown + 1, scale);
    let unit = |h: &Hole| Rect::from_min_size(all.min + vec2(h.x, h.y) * a, vec2(h.w, h.h) * a);
    w.scene.holes = [plan.daily].into_iter().chain(plan.modes).chain(plan.packs.iter().copied()).collect();
    w.scene.hot = None;
    let small_letters = scale <= 1.3;

    p.draw("title", false, |pen| {
        let at = all.min + vec2(plan.title.0, plan.title.1) * a;
        let font = skin::huge(pen.painter, plan.title.2);
        let d = skin::dot(pen.painter) * if small_letters { 2.0 } else { 1.0 };
        for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (0.0, 1.0), (0.0, 2.0), (-1.0, 2.0), (1.0, 2.0)] {
            pen.painter.text(at + vec2(x, y) * d, Align2::CENTER_CENTER, "Cafundó", font.clone(), INK);
        }
        pen.text(at, Align2::CENTER_CENTER, "Cafundó", font, PAPER);
    });
    if small_letters {
        let motto = p.t("motto");
        p.draw("motto", false, |pen| {
            let at = all.min + vec2(plan.title.0, plan.title.1 + 50.0) * a;
            let g = pen.painter.layout_no_wrap(motto.clone(), skin::small(pen.painter), PAPER);
            pen.plate(Rect::from_center_size(at, g.size() + vec2(28.0, 8.0)), 0.0, INK, egui::Stroke::NONE);
            pen.text(at, Align2::CENTER_CENTER, &motto, skin::small(pen.painter), PAPER);
        });
    }
    daily(p, w, unit(&plan.daily), a, small_letters);

    let modes = [("free", "m_free"), ("archive", "m_archive"), ("endless", "m_endless"), ("reverse", "m_reverse")];
    for (n, (id, icon)) in modes.into_iter().enumerate() {
        let (label, tip) = (p.t(id), p.t(&format!("{id}.tip")));
        let missed = if id == "archive" { (w.calendar.start.0..w.today.0).filter(|d| w.is_missed(cafundo_core::day::Day(*d))).count() } else { 0 };
        let note = match id {
            "archive" if missed > 0 => format!("{missed}"),
            "free" if w.save.current.as_ref().is_some_and(|m| m.mode == Mode::Free && !m.inside_out) => p.t("daily.resume"),
            "endless" if w.save.endless.is_some() => p.t("daily.resume"),
            _ => String::new(),
        };
        if chamber(p, w, id, icon, unit(&plan.modes[n]), &label, &note, &tip, n + 1) {
            match id {
                "free" => w.play(p.kit, Mode::Free, false),
                _ => p.kit.open(id),
            }
        }
    }
    let (label, tip) = (p.t("finds"), p.t("finds.tip"));
    if chamber(p, w, "finds", "m_finds", unit(&plan.packs[shown]), &label, "", &tip, shown + 5) {
        p.kit.open("finds");
    }
    for (n, h) in plan.packs.iter().enumerate().take(shown) {
        if ids.len() > ROW && n == ROW - 1 {
            let label = p.t(if small_letters { "pack.more" } else { "pack.more.short" });
            let new = ids[n..].iter().filter(|(_, _, seen, _)| *seen == 0).count();
            let note = match new {
                0 => String::new(),
                1 => p.t("pack.more.one"),
                _ => p.kit.texts.fill("pack.more.new", &[&new.to_string()]),
            };
            if chamber(p, w, "packs", "pack_outro", unit(h), &label, &note, "", n + 5) {
                p.kit.open("packs");
            }
            break;
        }
        let (id, name, seen, of) = &ids[n];
        let note = if *seen == 0 { p.t("pack.new") } else { p.kit.texts.fill("pack.seen", &[&seen.to_string(), &of.to_string()]) };
        let icon = format!("{id}/icone");
        let icon = if w.art.sprites.contains_key(&icon) { icon } else { "pack_outro".into() };
        if chamber(p, w, &format!("pack.{id}"), &icon, unit(h), name, &note, "", n + 5) {
            w.pack = id.clone();
            p.kit.open("pack");
        }
    }
    corner(p, w, all);
}

/// Options and way out, up in the sky where they are out of the way.
fn corner(p: &mut Page, w: &World, all: Rect) {
    for (n, (id, icon)) in [("options", "m_options"), ("quit", "m_exit")].into_iter().enumerate() {
        let label = p.t(id);
        let size = 92.0;
        let r = Rect::from_min_size(all.min + vec2(24.0 + n as f32 * (size + 20.0), 22.0), vec2(size, size));
        let hit = p.at(r, |p| {
            p.tip(label).item(id, r.size(), |pen, r, st| {
                skin::slab(pen, r, if st.focused { skin::PLUM_HOT } else { skin::PLUM }, INK, skin::PLUM_LIT);
                skin::aim(pen, r, st);
                art(pen, w, icon, r.center(), 2.0);
            })
        });
        if hit && id == "options" {
            p.kit.open("options");
        } else if hit {
            p.kit.back();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn chamber(p: &mut Page, w: &mut World, id: &str, icon: &str, r: Rect, label: &str, note: &str, tip: &str, which: usize) -> bool {
    let mut hot = false;
    let hit = p.at(r, |p| {
        p.tip(tip).item(id, r.size(), |pen, r, st| {
            hot = st.focused;
            let hop = if st.focused && (st.time * 3.0) as i64 % 2 == 0 { skin::dot(pen.painter) } else { 0.0 };
            let narrow = r.width() < 330.0;
            let long = |f| pen.painter.layout_no_wrap(label.to_owned(), f, PAPER).size().x;
            let font = if narrow || long(skin::body(pen.painter)) > r.width() - 190.0 { skin::small(pen.painter) } else { skin::body(pen.painter) };
            let k = if narrow { 1.0 } else { 3.0 };
            let side = if narrow { 40.0 } else { 90.0 };
            art(pen, w, icon, pos2(r.left() + side, r.center().y - hop), k);
            let x = r.left() + side * 1.86;
            let c = if st.focused { FOCUS } else { PAPER };
            if note.is_empty() {
                pen.text(pos2(x, r.center().y), Align2::LEFT_CENTER, label, font, c);
            } else {
                pen.text(pos2(x, r.center().y - 21.0), Align2::LEFT_CENTER, label, font, c);
                pen.text(pos2(x, r.center().y + 25.0), Align2::LEFT_CENTER, note, skin::small(pen.painter), SUN);
            }
            if st.focused {
                let d = skin::dot(pen.painter);
                skin::arrow(pen.painter, pos2(r.left() + d, r.center().y), d, true, FOCUS);
            }
        })
    });
    if hot {
        w.scene.hot = Some(which);
    }
    hit
}

fn daily(p: &mut Page, w: &mut World, r: Rect, a: f32, wide_letters: bool) {
    let found: Option<Match> = w.daily().cloned();
    let done = found.as_ref().is_some_and(Match::done);
    let streak = w.save.streak(w.today);
    let (title, date) = (p.t("daily"), w.today.long());
    let face = if done { "bolota_joy_big" } else { "bolota_calm_big" };
    let left = r.left() + 14.0 * a;
    let x = left + if wide_letters { 116.0 * a } else { 112.0 * a };
    p.draw("daily.art", false, |pen| {
        art(pen, w, face, pos2(left + 54.0 * a, r.center().y + 2.0 * a), a);
    });
    let streak_text = p.kit.texts.fill("daily.streak", &[&streak.to_string()]);
    let score = found.as_ref().filter(|_| done).map(|m| p.kit.texts.fill("daily.points", &[&m.points().to_string()]));
    p.draw("daily", false, |pen| {
        let q = pen.painter;
        let top = r.top() + if wide_letters { 17.0 } else { 13.0 } * a;
        pen.text(pos2(x, top), Align2::LEFT_TOP, &title, skin::body(q), SUN);
        pen.text(pos2(x, top + 48.0), Align2::LEFT_TOP, &date, skin::head(q), PAPER);
        let mut marks = pos2(x + 14.0, top + 132.0);
        if let Some(m) = found.as_ref().filter(|m| m.rounds.iter().any(|r| r.done)) {
            for round in &m.rounds {
                mark(pen, w, round, m.inside_out, marks);
                marks.x += 42.0;
            }
        } else if streak > 1 && wide_letters {
            pen.text(pos2(x, top + 116.0), Align2::LEFT_TOP, &streak_text, skin::small(q), SOFT);
        }
        if let Some(s) = &score {
            pen.text(pos2(r.right() - 16.0 * a, top), Align2::RIGHT_TOP, s, skin::body(q), PAPER);
        }
    });
    let label = p.t(if done { "daily.done" } else if found.is_some() { "daily.resume" } else { "daily.go" });
    let size = vec2(if wide_letters { r.right() - x - 14.0 * a } else { 380.0 }, 96.0);
    let at = if wide_letters { pos2(x, r.bottom() - 13.0 * a - size.y) } else { pos2(r.right() - size.x - 14.0 * a, r.center().y - size.y / 2.0 + 14.0) };
    let hit = p.at(Rect::from_min_size(at, size), |p| {
        if done { p.width(size.x).height(66.0).button("play", &label) } else { p.width(size.x).height(size.y).button("play", &skin::main(&label)) }
    });
    if hit {
        w.play(p.kit, Mode::Daily(w.today), false);
    }
}

/// One round of a match as a little object: what was found, or an empty hole.
pub fn mark(pen: &mut game_ui_kit::Pen, w: &World, r: &cafundo_core::save::Round, inside_out: bool, at: Pos2) {
    let d = skin::dot(pen.painter);
    match &r.given {
        Some(g) => {
            let n = tier_art(g.points, inside_out, g.tier == cafundo_core::bank::Tier::Trap && !inside_out);
            art(pen, w, piece(n, inside_out), at, 1.0);
        }
        None => {
            let c = if r.done { skin::CORAL_LIT } else { skin::DUSK };
            let q = pen.painter;
            if r.done {
                for k in -3..=3 {
                    for s in [-1.0, 1.0] {
                        q.rect_filled(Rect::from_center_size(at + vec2(k as f32, k as f32 * s) * d * 0.8, vec2(d, d)), 0.0, c);
                    }
                }
            } else {
                q.rect_filled(Rect::from_center_size(at, vec2(d * 4.0, d * 4.0)), 0.0, c);
            }
        }
    }
}
