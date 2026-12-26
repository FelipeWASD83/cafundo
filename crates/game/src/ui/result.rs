//! End of a match: the score, the seven rounds and, for the chosen one, the answers that were worth the most.

use cafundo_core::bank::{GENERAL, Answer, Question, Tier};
use cafundo_core::save::{Mode, Round};
use cafundo_core::score;
use cafundo_core::session::share;
use egui::{Align2, Color32, Rect, pos2, vec2};
use game_ui_kit::{Page, Pen, ToastKind};

use super::menu::mark;
use super::play::ink;
use super::skin::{self, INK, PAPER, PLUM, SOFT, SUN};
use super::{TIER_ART, TIER_COLORS, art, header, tier_art};
use crate::game::World;

/// Cuts a text that does not fit in one row.
pub fn cut(pen: &Pen, text: &str, font: &egui::FontId, wide: f32) -> String {
    let width = |t: &str| pen.painter.layout_no_wrap(t.to_owned(), font.clone(), PAPER).size().x;
    if width(text) <= wide {
        return text.to_owned();
    }
    let mut out: Vec<char> = text.chars().collect();
    while !out.is_empty() && width(&format!("{}...", out.iter().collect::<String>())) > wide {
        out.pop();
    }
    format!("{}...", out.iter().collect::<String>().trim_end())
}

fn mode_name(p: &Page, w: &World, mode: &Mode, inside_out: bool) -> String {
    let name = match mode {
        Mode::Daily(d) => format!("{} {}", p.t("book.diario"), d.short()),
        Mode::Archive(d) => format!("{} {}", p.t("book.arquivo"), d.short()),
        Mode::Free => p.t("book.livre"),
        Mode::Pack(id) => w.bank.pack(id).map_or(id.clone(), |k| k.info.name.clone()),
        Mode::Endless(id) if id == GENERAL => format!("{}: {}", p.t("endless"), p.t("general")),
        Mode::Endless(id) => format!("{}: {}", p.t("endless"), w.bank.pack(id).map_or(id, |k| &k.info.name)),
    };
    if inside_out { format!("{name}, {}", p.t("book.avesso")) } else { name }
}

pub fn draw(p: &mut Page, w: &mut World) {
    let Some(f) = &w.finished else {
        w.go_home(p.kit);
        return;
    };
    let (play, record) = (f.play.clone(), f.record);
    let inside_out = play.inside_out;
    let title = mode_name(p, w, &play.mode, inside_out);
    let all = p.ui.max_rect();
    let big_letters = w.save.options.scale > 1.3;
    let a = all.height() / 360.0;
    let c = ink(inside_out);
    let edge = if big_letters { 14.0 } else { 40.0 };
    let foot = if big_letters { 70.0 } else { 118.0 };
    let bottom = all.bottom() - foot;
    let left = if big_letters { all.left() + edge } else { all.left() + (w.scene.column() + 70.0) * a };
    let top = all.top() + if big_letters { 76.0 } else { 40.0 };
    let right = all.right() - edge;
    let middle = left + (right - left) * if big_letters { 0.48 } else { 0.43 };

    // Score.
    let new = record.is_some_and(|b| play.points() > b);
    let line = match record {
        None if matches!(play.mode, Mode::Daily(_)) => String::new(),
        None => p.t("result.first"),
        Some(_) if new => p.t("result.new"),
        Some(b) => p.kit.texts.fill("result.best", &[&b.to_string()]),
    };
    let endless = play.is_endless();
    let count = play.rounds.len();
    let of = match count {
        _ if !endless => p.t("points.of"),
        1 => p.t("result.one"),
        n => p.kit.texts.fill("result.questions", &[&n.to_string()]),
    };
    let say = w.say.text.clone();
    p.draw("score", false, |pen| {
        if big_letters {
            let plate = Rect::from_min_max(pos2(left, all.top() + 10.0), pos2(right, all.top() + 66.0));
            skin::slab(pen, plate, c.fill, INK, c.lit);
            pen.text(plate.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, format!("{} {of}", play.points()), skin::head(pen.painter), c.text);
            let small = skin::small(pen.painter);
            pen.text(plate.right_center() - vec2(16.0, 0.0), Align2::RIGHT_CENTER, &title, small, c.soft);
            return;
        }
        let x = all.left() + w.scene.column() * a;
        let wide = (w.scene.column() * 2.0 - 24.0).min(130.0) * a;
        let plate = Rect::from_center_size(pos2(x, all.top() + 270.0 * a), vec2(wide, 292.0));
        skin::slab(pen, plate, c.fill, INK, c.lit);
        let q = pen.painter;
        pen.text(pos2(x, plate.top() + 14.0), Align2::CENTER_TOP, cut(pen, &title, &skin::small(q), wide - 20.0), skin::small(q), c.soft);
        pen.text(pos2(x, plate.top() + 118.0), Align2::CENTER_CENTER, play.points(), skin::huge(q, if play.points() >= 10000 { 96.0 } else if play.points() >= 1000 { 118.0 } else { 150.0 }), c.text);
        pen.text(pos2(x, plate.top() + 196.0), Align2::CENTER_CENTER, &of, skin::small(q), c.soft);
        pen.text(pos2(x, plate.bottom() - 46.0), Align2::CENTER_CENTER, cut(pen, &line, &skin::small(q), wide - 20.0), skin::small(q), if new { if inside_out { skin::WINE } else { SUN } } else { c.text });
        if !say.is_empty() {
            let f = skin::small(q);
            let size = q.layout(say.clone(), f.clone(), INK, wide - 40.0).size();
            let bubble = Rect::from_min_size(pos2(x - size.x / 2.0 - 20.0, all.top() + 112.0 * a - size.y - 24.0), size + vec2(40.0, 24.0));
            skin::slab(pen, bubble, PAPER, INK, Color32::WHITE);
            pen.wrapped(bubble.shrink2(vec2(20.0, 12.0)), &say, f, INK);
        }
    });

    // Rounds.
    let row = w.finished.as_ref().map_or(0, |f| f.row);
    let gap = if big_letters { 6.0 } else { 14.0 };
    let high = (bottom - top - gap * 6.0) / 7.0;
    let mut chosen = row;
    let nothing = p.t("no.answer");
    if endless {
        // As many rounds as it lasted, the best ones first.
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by_key(|n| std::cmp::Reverse(play.rounds[*n].points()));
        let window = Rect::from_min_max(pos2(left - 14.0, top - 8.0), pos2(middle - 20.0, bottom + 8.0));
        p.at(window, |p| {
            p.list("rounds", window.height(), |p| {
                p.ui.spacing_mut().item_spacing.y = gap;
                p.space(if gap > 8.0 { 0.0 } else { 2.0 });
                let wide = p.ui.available_width() - 34.0;
                for n in order {
                    let id = format!("round{n}");
                    let r = &play.rounds[n];
                    let hit = p.row(|p| {
                        p.space(14.0);
                        p.item(&id, vec2(wide, high), |pen, rect, st| round_row(pen, w, r, &nothing, inside_out, n == row, rect, st))
                    });
                    if hit || p.kit.focus() == Some(id.as_str()) {
                        chosen = n;
                    }
                }
            });
        });
    }
    for (n, r) in play.rounds.iter().enumerate().take(if endless { 0 } else { count }) {
        let at = Rect::from_min_size(pos2(left, top + n as f32 * (high + gap)), vec2(middle - left - 26.0, high));
        let id = format!("round{n}");
        let hit = p.at(at, |p| p.item(&id, at.size(), |pen, rect, st| round_row(pen, w, r, &nothing, inside_out, n == row, rect, st)));
        // Walking over a round is enough to open it.
        if hit || p.kit.focus() == Some(id.as_str()) {
            chosen = n;
        }
    }
    if let Some(f) = &mut w.finished {
        f.row = chosen;
    }
    let paper = Rect::from_min_max(pos2(middle, top), pos2(right, bottom));
    let r = &play.rounds[chosen];
    let texts = Texts { places: p.t("no.answer"), tiers: std::array::from_fn(|n| p.t(&format!("tier.{}", Tier::STEPS[n].points()))), trap: p.t("tier.15") };
    p.draw("answers", false, |pen| answers(pen, w, r, inside_out, paper, &texts));

    // What can be done now.
    let again = !matches!(play.mode, Mode::Daily(_) | Mode::Archive(_));
    let refused = play.rounds.iter().any(|r| r.refused.iter().any(|x| x.accepted.is_none()));
    let y = all.bottom() - foot + if big_letters { 8.0 } else { 12.0 };
    let labels = [p.t(if again { "result.again" } else { "result.copy" }), p.t("result.copy"), p.t("result.contest"), p.t("result.home")];
    let ids: &[(&str, usize)] = if again { &[("again", 0), ("copy", 1), ("contest", 2), ("home", 3)] } else { &[("copy", 0), ("contest", 2), ("home", 3)] };
    let mut x = left;
    let mut clicked = None;
    for (k, (id, label)) in ids.iter().enumerate() {
        let label = &labels[*label];
        let main = k == 0;
        let font = |p: &Page, main: bool| if main && !big_letters { skin::big(p.ui.painter()) } else { skin::body(p.ui.painter()) };
        let f = font(p, main);
        let long = p.ui.painter().layout_no_wrap(label.clone(), f, PAPER).size().x + if big_letters { 24.0 } else if main { 72.0 } else { 48.0 };
        let size = vec2(long, if big_letters { 50.0 } else if main { 90.0 } else { 62.0 });
        let at = Rect::from_min_size(pos2(x, y + if main || big_letters { 0.0 } else { 14.0 }), size);
        let why = (*id == "contest" && !refused).then(|| p.t("result.contest.none"));
        let shown = if main && !big_letters { skin::main(label) } else { label.clone() };
        if p.at(at, |p| p.disabled(why).width(size.x).height(size.y).button(id, &shown)) {
            clicked = Some(*id);
        }
        x += long + if big_letters { 14.0 } else { 26.0 };
    }
    if p.kit.focus().is_none() {
        p.kit.set_focus(ids[0].0);
    }
    match clicked {
        Some("again") => {
            w.finished = None;
            w.play(p.kit, play.mode.clone(), inside_out);
        }
        Some("copy") => {
            let streak = if matches!(play.mode, Mode::Daily(_)) { w.save.streak(w.today) } else { 0 };
            p.ui.ctx().copy_text(share(&play, &title, streak));
            w.toasts.push((p.t("copied"), ToastKind::Good));
        }
        Some("contest") => p.kit.open("contest"),
        Some("home") => w.go_home(p.kit),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn round_row(pen: &mut Pen, w: &World, r: &Round, nothing: &str, inside_out: bool, open: bool, rect: Rect, st: &game_ui_kit::State) {
    let c = ink(inside_out);
    let fill = if open { if inside_out { SUN } else { skin::PLUM_HOT } } else { c.fill };
    skin::slab(pen, rect, fill, INK, c.lit);
    skin::aim(pen, rect, st);
    if open {
        // A tongue that joins the round to the paper beside it.
        let d = skin::dot(pen.painter);
        skin::arrow(pen.painter, pos2(rect.right() + d * 7.0, rect.center().y), d, true, PAPER);
    }
    let q = pen.painter;
    let small = skin::small(q);
    mark(pen, w, r, inside_out, pos2(rect.left() + 42.0, rect.center().y));
    let x = rect.left() + 84.0;
    let points = pen.text(rect.right_center() - vec2(20.0, 0.0), Align2::RIGHT_CENTER, r.points(), skin::body(q), c.text);
    let wide = points.left() - x - 20.0;
    let name = r.given.as_ref().map_or(nothing.to_owned(), |g| g.name.clone());
    if rect.height() > 84.0 {
        let text = cut(pen, &r.text, &small, wide);
        pen.text(pos2(x, rect.center().y - 24.0), Align2::LEFT_CENTER, text, small, c.soft);
        let font = skin::body(q);
        let name = cut(pen, &name, &font, wide);
        pen.text(pos2(x, rect.center().y + 20.0), Align2::LEFT_CENTER, name, font, c.text);
    } else {
        let name = cut(pen, &name, &small, wide);
        pen.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, name, small, c.text);
    }
}

struct Texts {
    places: String,
    tiers: [String; 5],
    trap: String,
}

fn answers(pen: &mut Pen, w: &World, r: &Round, inside_out: bool, paper: Rect, t: &Texts) {
    skin::slab(pen, paper, PAPER, INK, Color32::WHITE);
    let small = skin::small(pen.painter);
    let body = skin::body(pen.painter);
    let pad = if paper.width() < 500.0 { 14.0 } else { 30.0 };
    let (x, wide) = (paper.left() + pad, paper.width() - pad * 2.0);
    let title = if paper.height() > 600.0 { skin::head(pen.painter) } else { small.clone() };
    let mut y = pen.wrapped(Rect::from_min_size(pos2(x, paper.top() + pad * 0.7), vec2(wide, 200.0)), &r.text, title, INK).bottom() + 10.0;
    let Some(q) = w.bank.question(&r.question) else { return };
    let mine = r.given.as_ref().map(|g| g.name.as_str());
    let end = paper.bottom() - pad * 0.6;
    let faded = Color32::from_rgb(112, 58, 92);
    if mine.is_none() {
        y = pen.text(pos2(x, y), Align2::LEFT_TOP, &t.places, small.clone(), skin::WINE).bottom() + 14.0;
    }
    let row = |pen: &mut Pen, y: &mut f32, place: Option<usize>, a: &Answer, points: u32| -> bool {
        let shown = if place.is_some() { String::new() } else { a.what.clone() };
        let indent = 58.0;
        let what = pen.painter.layout(shown.clone(), small.clone(), INK, wide - indent);
        let tall = 46.0 + if shown.is_empty() { 0.0 } else { what.size().y + 4.0 };
        if *y + tall > end {
            return false;
        }
        if mine == Some(a.name.as_str()) {
            pen.painter.rect_filled(Rect::from_min_size(pos2(x - 8.0, *y - 1.0), vec2(wide + 16.0, tall)), 0.0, SUN);
        }
        match place {
            Some(n) => {
                pen.text(pos2(x + indent - 16.0, *y + 22.0), Align2::RIGHT_CENTER, format!("{n}ª"), small.clone(), faded);
                pen.text(pos2(x + wide, *y + 22.0), Align2::RIGHT_CENTER, points, small.clone(), faded);
            }
            None => {
                let n = tier_art(points, false, a.tier == Tier::Trap);
                art(pen, w, TIER_ART[n], pos2(x + 20.0, *y + 22.0), 1.0);
            }
        }
        let name = cut(pen, &a.name, &body, wide - indent - if place.is_some() { 80.0 } else { 0.0 });
        pen.text(pos2(x + indent, *y + 22.0), Align2::LEFT_CENTER, name, body.clone(), INK);
        if !shown.is_empty() {
            pen.wrapped(Rect::from_min_size(pos2(x + indent, *y + 44.0), vec2(wide - indent, 200.0)), shown, small.clone(), faded);
        }
        *y += tall + 6.0;
        true
    };
    if inside_out {
        let own = q.answers.iter().position(|a| mine == Some(a.name.as_str()));
        // Leaves room for where mine was, when it is far down.
        let room = ((end - y) / 52.0) as usize;
        let far = own.filter(|n| *n >= room);
        for (n, a) in q.answers.iter().enumerate().take(if far.is_some() { room.saturating_sub(2) } else { room }) {
            row(pen, &mut y, Some(n + 1), a, score::by_place(n, q.tied));
        }
        if let Some(n) = far {
            let d = skin::dot(pen.painter);
            for k in 0..3 {
                pen.painter.rect_filled(Rect::from_center_size(pos2(x + 30.0, y + 10.0 + k as f32 * d * 4.0), vec2(d, d) * 2.0), 0.0, faded);
            }
            y += 48.0;
            row(pen, &mut y, Some(n + 1), &q.answers[n], score::by_place(n, q.tied));
        }
        return;
    }
    let heading = |pen: &mut Pen, y: &mut f32, text: &str, n: usize| {
        let bar = Rect::from_min_size(pos2(x - 8.0, *y), vec2(wide + 16.0, 40.0));
        if bar.bottom() + 50.0 < end {
            pen.plate(bar, 0.0, INK, egui::Stroke::NONE);
            pen.text(bar.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, text, small.clone(), TIER_COLORS[n]);
        }
        *y = bar.bottom() + 8.0;
    };
    for (list, name, n, share_of) in best(q, r, &t.tiers, &t.trap) {
        if y + 100.0 > end {
            break;
        }
        heading(pen, &mut y, &name, n);
        let stop = y + (end - y) * share_of;
        for a in list {
            if y > stop || !row(pen, &mut y, None, a, a.tier.points()) {
                break;
            }
        }
        y += 8.0;
    }
}

/// Mine first when it was not one of the best, then the relics and what came close to them.
fn best<'a>(q: &'a Question, r: &Round, tiers: &[String; 5], trap: &str) -> Vec<(Vec<&'a Answer>, String, usize, f32)> {
    let of = |t: Tier| q.answers.iter().filter(move |a| a.tier == t).collect::<Vec<_>>();
    let mut out = vec![];
    let mine = r.given.as_ref().and_then(|g| q.answers.iter().find(|a| a.name == g.name)).filter(|a| a.tier.points() < 85);
    if let Some(a) = mine {
        let step = tier_art(a.tier.points(), false, a.tier == Tier::Trap);
        out.push((vec![a], if step == 5 { trap.to_owned() } else { tiers[step].clone() }, step, 1.0));
    }
    out.push((of(Tier::Bottom), tiers[4].clone(), 4, 0.6));
    out.push((of(Tier::Deep), tiers[3].clone(), 3, 0.8));
    if mine.is_none_or(|a| a.tier != Tier::Trap) && !of(Tier::Trap).is_empty() {
        out.push((of(Tier::Trap), trap.to_owned(), 5, 1.0));
    }
    out
}

/// Refused answers of the match, for the player to have the last word.
pub fn contest(p: &mut Page, w: &mut World) {
    let title = p.t("contest.title");
    let r = header(p, &title, 1500.0);
    let Some(f) = &w.finished else {
        p.kit.back();
        return;
    };
    let body = p.t("contest.body");
    let mut top = r.top();
    p.draw("body", false, |pen| {
        top = pen.wrapped(Rect::from_min_size(r.min, vec2(r.width(), 200.0)), &body, skin::small(pen.painter), SOFT).bottom() + 24.0;
    });
    let rows: Vec<(usize, usize, String, String, String, Option<Tier>)> = f
        .play
        .rounds
        .iter()
        .enumerate()
        .flat_map(|(n, r)| r.refused.iter().enumerate().map(move |(k, x)| (n, k, r.text.clone(), x.text.clone(), x.why.clone(), x.accepted)))
        .collect();
    let mut picked = None;
    let window = Rect::from_min_max(pos2(r.left(), top), r.max);
    p.at(window, |p| {
        p.list("refused", window.height(), |p| {
            p.space(8.0);
            for (n, k, question, text, why, accepted) in &rows {
                let wide = (p.ui.available_width() - 40.0).min(1500.0);
                let done = accepted.map(|t| p.kit.texts.fill("contest.accepted", &[&t.points().to_string()]));
                p.ui.horizontal(|ui| ui.add_space(20.0));
                if p.item(&format!("refused{n}.{k}"), vec2(wide, 112.0), |pen, rect, st| {
                    skin::slab(pen, rect, if st.focused { skin::PLUM_HOT } else { PLUM }, INK, skin::PLUM_LIT);
                    skin::aim(pen, rect, st);
                    let small = skin::small(pen.painter);
                    let x = rect.left() + 28.0;
                    let title = cut(pen, text, &skin::body(pen.painter), wide - 56.0);
                    pen.text(pos2(x, rect.top() + 32.0), Align2::LEFT_CENTER, title, skin::body(pen.painter), PAPER);
                    let line = done.clone().unwrap_or_else(|| format!("{question}: {why}"));
                    let line = cut(pen, &line, &small, wide - 56.0);
                    pen.text(pos2(x, rect.bottom() - 30.0), Align2::LEFT_CENTER, line, small, if done.is_some() { skin::FOCUS } else { SOFT });
                }) && accepted.is_none()
                {
                    picked = Some((*n, *k));
                }
                p.space(18.0);
            }
        });
    });
    if picked.is_some() {
        w.dispute = picked;
        p.kit.open("tier");
    }
}

pub fn tier(p: &mut Page, w: &mut World) {
    let Some((n, k)) = w.dispute else {
        p.kit.back();
        return;
    };
    let Some((text, inside_out)) = w.finished.as_ref().map(|f| (f.play.rounds[n].refused[k].text.clone(), f.play.inside_out)) else { return };
    let title = p.t("contest.title");
    let r = header(p, &title, 1500.0);
    let asked = p.kit.texts.fill(if inside_out { "contest.tier.reverse" } else { "contest.tier" }, &[&text]);
    let mut top = r.top();
    p.draw("asked", false, |pen| {
        top = pen.wrapped(Rect::from_min_size(r.min, vec2(r.width(), 200.0)), &asked, skin::head(pen.painter), PAPER).bottom() + 40.0;
    });
    let gap = 24.0;
    let wide = ((r.width() - gap * 4.0) / 5.0).min(380.0);
    let high = (r.bottom() - top - 20.0).min(420.0);
    let mut picked = None;
    for (n, t) in Tier::STEPS.into_iter().enumerate() {
        let (name, what) = (p.t(&format!("tier.{}", t.points())), p.t(&format!("tier.{}.what", t.points())));
        let at = Rect::from_min_size(pos2(r.left() + n as f32 * (wide + gap), top), vec2(wide, high));
        let hit = p.at(at, |p| {
            p.item(&format!("tier{n}"), at.size(), |pen, rect, st| {
                skin::slab(pen, rect, if st.focused { skin::PLUM_HOT } else { PLUM }, INK, TIER_COLORS[n]);
                skin::aim(pen, rect, st);
                let x = rect.center().x;
                let small = skin::small(pen.painter);
                let roomy = rect.height() > 380.0;
                art(pen, w, TIER_ART[n], pos2(x, rect.top() + if roomy { 90.0 } else { 40.0 }), if roomy { 3.0 } else { 1.0 });
                let points = if inside_out { String::new() } else { t.points().to_string() };
                pen.text(pos2(x, rect.top() + if roomy { 200.0 } else { 96.0 }), Align2::CENTER_CENTER, points, skin::big(pen.painter), TIER_COLORS[n]);
                let mut y = rect.top() + if roomy { 250.0 } else { 130.0 };
                for (t, c) in [(&name, PAPER), (&what, SOFT)].into_iter().take(if roomy { 2 } else { 1 }) {
                    let g = pen.painter.layout(t.clone(), small.clone(), c, wide - 20.0);
                    for row in g.rows.iter().map(|r| r.text().trim().to_owned()).collect::<Vec<_>>() {
                        pen.text(pos2(x, y), Align2::CENTER_TOP, row, small.clone(), c);
                        y += 34.0;
                    }
                    y += 6.0;
                }
            })
        });
        if hit {
            picked = Some(t);
        }
    }
    if let Some(t) = picked {
        w.accept(t);
        w.toasts.push((p.kit.texts.fill("contest.done", &[&text]), ToastKind::Good));
        p.kit.back();
        let left = w.finished.as_ref().is_some_and(|f| f.play.rounds.iter().any(|r| r.refused.iter().any(|x| x.accepted.is_none())));
        if !left {
            p.kit.back();
        }
    }
}
