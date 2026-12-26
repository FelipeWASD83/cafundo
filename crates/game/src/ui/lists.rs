//! Screens around the match: pause, packs, inside out, missed days, finds and options.

use cafundo_core::bank::{GENERAL, Pack};
use cafundo_core::day::Day;
use cafundo_core::save::{Clock, Mode};
use egui::{Align2, Color32, Rect, pos2, vec2};
use game_ui_kit::Page;

use super::result::cut;
use super::skin::{self, FOCUS, INK, PAPER, PLUM, PLUM_HOT, PLUM_LIT, SOFT, SUN};
use super::{TIER_ART, art, header, tier_art};
use crate::game::{LIMITS, News, World};
use crate::update;

pub fn pause(p: &mut Page, w: &mut World) {
    let all = p.ui.max_rect();
    let (title, body) = (p.t("pause.title"), p.t("pause.body"));
    let small = w.save.options.scale > 1.3;
    let size = vec2(760.0f32.min(all.width() - 60.0), if small { 460.0 } else { 520.0 });
    let r = Rect::from_center_size(all.center(), size);
    p.draw("pause", false, |pen| {
        skin::slab(pen, r, PLUM, INK, PLUM_LIT);
        pen.text(pos2(r.center().x, r.top() + 22.0), Align2::CENTER_TOP, &title, skin::big(pen.painter), PAPER);
        let small = skin::small(pen.painter);
        let g = pen.painter.layout(body.clone(), small.clone(), SOFT, r.width() - 80.0);
        for (n, row) in g.rows.iter().map(|r| r.text().trim().to_owned()).collect::<Vec<_>>().into_iter().enumerate() {
            pen.text(pos2(r.center().x, r.top() + 104.0 + n as f32 * 36.0), Align2::CENTER_TOP, row, small.clone(), SOFT);
        }
    });
    let wide = r.width() - 120.0;
    let place = |y: f32, h: f32| Rect::from_min_size(pos2(r.left() + 60.0, r.bottom() - y), vec2(wide, h));
    let (go, options, leave, tip) = (p.t("pause.go"), p.t("options"), p.t("pause.leave"), p.t("pause.leave.tip"));
    let high = if small { 84.0 } else { 100.0 };
    if p.at(place(188.0 + high, high), |p| p.is_back().width(wide).height(high).button("go", &skin::main(&go))) {
        p.kit.back();
    }
    if p.at(place(166.0, 62.0), |p| p.width(wide).button("options", &options)) {
        p.kit.open("options");
    }
    if p.at(place(82.0, 62.0), |p| p.tip(tip).width(wide).button("leave", &leave)) {
        w.go_home(p.kit);
    }
}

/// Three numbers side by side, each one over its name.
fn numbers(p: &mut Page, id: &str, r: Rect, all: &[(String, String)]) {
    p.draw(id, false, |pen| {
        let each = r.width() / all.len() as f32;
        for (n, (name, value)) in all.iter().enumerate() {
            let x = r.left() + each * n as f32;
            pen.text(pos2(x, r.top()), Align2::LEFT_TOP, value, skin::big(pen.painter), PAPER);
            pen.text(pos2(x, r.top() + 72.0), Align2::LEFT_TOP, name, skin::small(pen.painter), SOFT);
        }
    });
}

fn icon_of(w: &World, id: &str) -> String {
    let own = format!("{id}/icone");
    if w.art.sprites.contains_key(&own) { own } else if id == GENERAL { "m_free".into() } else { "pack_outro".into() }
}

fn seen_of(w: &World, k: &Pack) -> usize {
    k.questions.iter().filter(|q| w.save.seen.contains(&q.id)).count()
}

pub fn pack(p: &mut Page, w: &mut World) {
    let Some(k) = w.bank.pack(&w.pack) else {
        p.kit.back();
        return;
    };
    let (id, name, line) = (k.info.id.clone(), k.info.name.clone(), k.info.line.clone());
    let (seen, of) = (seen_of(w, k), k.questions.len());
    let r = header(p, &name, 1700.0);
    let small = w.save.options.scale > 1.3;
    let side = if small { 210.0 } else { (r.width() * 0.32).min(560.0) };
    let icon = icon_of(w, &id);
    let progress = p.kit.texts.fill("pack.progress", &[&seen.to_string(), &of.to_string()]);
    let left = if seen < of { p.kit.texts.fill("pack.left", &[&(of - seen).to_string()]) } else { p.t("pack.whole") };
    let x = r.left() + side + if small { 24.0 } else { 60.0 };
    let wide = r.right() - x - 40.0;
    let plate = Rect::from_min_size(r.min, vec2(r.width(), if small { r.height() } else { 580.0f32.min(r.height()) }));
    let picture = Rect::from_min_size(r.min + vec2(20.0, 20.0), vec2(side - 20.0, if small { side - 20.0 } else { plate.height() - 40.0 }));
    let mut y = r.top() + if small { 16.0 } else { 34.0 };
    p.draw("pack", false, |pen| {
        skin::slab(pen, plate, PLUM, INK, PLUM_LIT);
        pen.plate(picture, 0.0, Color32::from_rgb(36, 16, 51), egui::Stroke::NONE);
        art(pen, w, &icon, picture.center(), if small { 5.0 } else { 12.0 });
        let small = skin::small(pen.painter);
        y = pen.wrapped(Rect::from_min_size(pos2(x, y), vec2(wide, 200.0)), &line, skin::body(pen.painter), PAPER).bottom() + 24.0;
        // How much of the pack was dug, as earth taken out of a trench.
        let d = skin::dot(pen.painter);
        let track = Rect::from_min_size(pos2(x, y), vec2(wide.min(900.0), d * 8.0));
        pen.painter.rect_filled(track.expand(d), 0.0, INK);
        pen.painter.rect_filled(track, 0.0, Color32::from_rgb(150, 98, 60));
        pen.painter.rect_filled(Rect::from_min_size(track.min, vec2(track.width() * seen as f32 / of.max(1) as f32, track.height())), 0.0, SUN);
        y = pen.wrapped(Rect::from_min_size(pos2(x, track.bottom() + 12.0), vec2(wide, 200.0)), format!("{progress}. {left}"), small, PAPER).bottom() + 30.0;
    });
    let mode = Mode::Pack(id);
    let book = w.save.books.get(&mode.book(false)).copied().unwrap_or_default();
    let shown = |n: u32| if book.matches == 0 { "0".to_owned() } else { n.to_string() };
    let all = [(p.t("pack.best"), shown(book.best)), (p.t("pack.mean"), shown(book.mean())), (p.t("pack.matches"), book.matches.to_string())];
    if !small {
        numbers(p, "book", Rect::from_min_size(pos2(x, y), vec2(wide.min(900.0), 120.0)), &all);
        y += 160.0;
    }
    let kept = w.save.current.as_ref().is_some_and(|m| m.mode == mode && !m.inside_out);
    let (dig, turned, tip) = (p.t(if kept { "daily.resume" } else { "pack.dig" }), p.t("pack.reverse"), p.t("reverse.tip"));
    let y = y.min(plate.bottom() - if small { 96.0 } else { 124.0 });
    let (first, second, high) = if small { ((wide - 20.0) * 0.52, (wide - 20.0) * 0.48, 84.0) } else { (440.0, 320.0, 100.0) };
    if p.at(Rect::from_min_size(pos2(x, y), vec2(first, high)), |p| p.width(first).height(high).button("dig", &skin::main(&dig))) {
        w.play(p.kit, mode.clone(), false);
    }
    if p.at(Rect::from_min_size(pos2(x + first + if small { 20.0 } else { 40.0 }, y + (high - 62.0) / 2.0), vec2(second, 62.0)), |p| p.tip(tip).width(second).button("turned", &turned)) {
        w.play(p.kit, mode, true);
    }
}

fn mode_of(id: &str) -> Mode {
    if id == GENERAL { Mode::Free } else { Mode::Pack(id.to_owned()) }
}

/// A plate for each pack, in as many columns as fit. Gives back the chosen one.
fn plates(p: &mut Page, w: &World, r: Rect, ids: &[String], book: impl Fn(&str) -> String) -> Option<String> {
    let gap = 24.0;
    let columns = ((r.width() / 480.0) as usize).clamp(1, if ids.len() == 4 { 2 } else { 3 });
    let high = if w.save.options.scale > 1.3 { 128.0 } else { 200.0 };
    let wide = (r.width() - 40.0 - gap * (columns - 1) as f32) / columns as f32;
    let mut picked = None;
    p.at(r, |p| {
        p.list("plates", r.height(), |p| {
            p.space(14.0);
            for (line, group) in ids.chunks(columns).enumerate() {
                p.row(|p| {
                    p.ui.spacing_mut().item_spacing.x = gap;
                    p.space(14.0);
                    for (n, id) in group.iter().enumerate() {
                        let Some(k) = w.bank.pack(id) else { continue };
                        let book = book(id);
                        let kept = w.save.endless.as_ref().filter(|m| m.mode.book(false) == book);
                        let book = w.save.books.get(&book).copied().unwrap_or_default();
                        let note = if let Some(m) = kept {
                            p.kit.texts.fill("endless.kept", &[&m.points().to_string()])
                        } else if book.matches > 0 { format!("{} {}", p.t("pack.best").to_lowercase(), book.best) } else { p.t("pack.none.short") };
                        let icon = icon_of(w, id);
                        let name = if id == GENERAL { p.t("general") } else { k.info.name.clone() };
                        if p.item(&format!("plate{}", line * columns + n), vec2(wide, high), |pen, rect, st| {
                            skin::slab(pen, rect, if st.focused { PLUM_HOT } else { PLUM }, INK, PLUM_LIT);
                            skin::aim(pen, rect, st);
                            let big = high > 150.0;
                            art(pen, w, &icon, pos2(rect.left() + if big { 104.0 } else { 64.0 }, rect.center().y), if big { 3.0 } else { 2.0 });
                            let x = rect.left() + if big { 200.0 } else { 124.0 };
                            let body = skin::body(pen.painter);
                            let name = cut(pen, &name, &body, rect.right() - x - 12.0);
                            pen.text(pos2(x, rect.center().y - 22.0), Align2::LEFT_CENTER, name, body, PAPER);
                            let small = skin::small(pen.painter);
                            let note = cut(pen, &note, &small, rect.right() - x - 12.0);
                            pen.text(pos2(x, rect.center().y + 26.0), Align2::LEFT_CENTER, note, small, SOFT);
                        }) {
                            picked = Some(id.clone());
                        }
                    }
                });
                p.space(gap);
            }
        });
    });
    picked
}

pub fn packs(p: &mut Page, w: &mut World) {
    let title = p.t("pack.all");
    let r = header(p, &title, 1700.0);
    let ids: Vec<String> = w.bank.packs.iter().map(|k| k.info.id.clone()).filter(|i| i != GENERAL).collect();
    if let Some(id) = plates(p, w, r, &ids, |id| mode_of(id).book(false)) {
        w.pack = id;
        p.kit.open("pack");
    }
}

pub fn reverse(p: &mut Page, w: &mut World) {
    let title = p.t("reverse.title");
    let r = header(p, &title, 1700.0);
    let (body, pick) = (p.t("reverse.body"), p.t("reverse.pick"));
    let mut y = r.top();
    p.draw("body", false, |pen| {
        let small = skin::small(pen.painter);
        // Cream paper with dark letters: the look the match is going to have.
        let wide = r.width().min(1300.0);
        let size = pen.painter.layout(body.clone(), small.clone(), INK, wide - 60.0).size();
        let plate = Rect::from_min_size(pos2(r.left(), y), vec2(wide, size.y + 40.0));
        skin::slab(pen, plate, PAPER, INK, Color32::WHITE);
        pen.wrapped(plate.shrink2(vec2(30.0, 20.0)), &body, small, INK);
        y = pen.text(pos2(r.left(), plate.bottom() + 28.0), Align2::LEFT_TOP, &pick, skin::body(pen.painter), PAPER).bottom() + 10.0;
    });
    let ids: Vec<String> = w.bank.packs.iter().filter(|k| k.questions.iter().filter(|q| q.reverse).count() >= 7).map(|k| k.info.id.clone()).collect();
    if let Some(id) = plates(p, w, Rect::from_min_max(pos2(r.left(), y), r.max), &ids, |id| mode_of(id).book(true)) {
        w.play(p.kit, mode_of(&id), true);
    }
}

pub fn endless(p: &mut Page, w: &mut World) {
    let title = p.t("endless");
    let r = header(p, &title, 1700.0);
    let rules = [("lamp_off", p.t("endless.rule.miss")), ("tier_100", p.t("endless.rule.relic")), ("fuse", p.t("endless.rule.fuse"))];
    let small = w.save.options.scale > 1.3;
    let mut y = r.top();
    p.draw("rules", false, |pen| {
        let f = skin::small(pen.painter);
        // Three rules side by side, each one with its drawing; one over the other when the letters are big.
        let gap = 24.0;
        let each = if small { r.width() } else { (r.width() - gap * 2.0) / 3.0 };
        let side = if small { 72.0 } else { 104.0 };
        let high = rules.iter().map(|(_, t)| pen.painter.layout(t.clone(), f.clone(), PAPER, each - side - 24.0).size().y).fold(if small { 34.0 } else { 56.0 }, f32::max) + if small { 6.0 } else { 28.0 };
        for (n, (icon, text)) in rules.iter().enumerate() {
            let at = if small { pos2(r.left(), y + n as f32 * (high + 4.0)) } else { pos2(r.left() + n as f32 * (each + gap), y) };
            let rect = Rect::from_min_size(at, vec2(each, high));
            pen.plate(rect, 0.0, Color32::from_rgb(36, 16, 51), egui::Stroke::NONE);
            art(pen, w, icon, pos2(rect.left() + side / 2.0, rect.center().y), if small { 1.0 } else { 1.5 });
            let tall = pen.painter.layout(text.clone(), f.clone(), PAPER, each - side - 24.0).size().y;
            pen.wrapped(Rect::from_min_size(pos2(rect.left() + side, rect.center().y - tall / 2.0), vec2(each - side - 24.0, tall)), text, f.clone(), PAPER);
        }
        y += if small { (high + 4.0) * 3.0 } else { high };
    });
    if !small {
        let pick = p.t("reverse.pick");
        p.draw("pick", false, |pen| {
            y = pen.text(pos2(r.left(), y + 28.0), Align2::LEFT_TOP, &pick, skin::body(pen.painter), PAPER).bottom();
        });
    }
    let ids: Vec<String> = w.bank.packs.iter().map(|k| k.info.id.clone()).collect();
    if let Some(id) = plates(p, w, Rect::from_min_max(pos2(r.left(), y + 10.0), r.max), &ids, |id| Mode::Endless(id.to_owned()).book(false)) {
        w.play(p.kit, Mode::Endless(id), false);
    }
}

/// Days of a month as a calendar: the ones that were missed can be dug.
pub fn archive(p: &mut Page, w: &mut World) {
    let title = p.t("archive");
    let r = header(p, &title, 1500.0);
    let small = w.save.options.scale > 1.3;
    let (year, month) = w.month;
    let first = Day::new(year, month, 1);
    let next = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let before = if month == 1 { (year - 1, 12) } else { (year, month - 1) };
    let days = Day::new(next.0, next.1, 1).0 - first.0;
    let (start, today) = (w.calendar.start, w.today);
    let missed = (0..days).filter(|n| w.is_missed(Day(first.0 + n))).count();
    let count = if missed == 0 { p.t("archive.none") } else if missed == 1 { p.t("archive.one") } else { p.kit.texts.fill("archive.count", &[&missed.to_string()]) };
    let head = if small { 56.0 } else { 80.0 };
    let name = format!("{} de {year}", first.month_name());
    let gap = if small { 6.0 } else { 14.0 };
    let wide = r.width().min(1500.0);
    let cell = vec2((wide - gap * 6.0) / 7.0, ((r.height() - head - 46.0 - gap * 6.0) / 6.0).min(120.0));
    let left = r.left();
    p.draw("month", false, |pen| {
        pen.text(pos2(left + 150.0, r.top() + 30.0), Align2::LEFT_CENTER, &name, skin::head(pen.painter), SUN);
        pen.text(pos2(left + wide, r.top() + 30.0), Align2::RIGHT_CENTER, &count, skin::small(pen.painter), PAPER);
        for (n, d) in ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"].iter().enumerate() {
            let x = left + n as f32 * (cell.x + gap) + cell.x / 2.0;
            pen.text(pos2(x, r.top() + head + 16.0), Align2::CENTER_CENTER, d, skin::small(pen.painter), SOFT);
        }
    });
    if p.kit.focus().is_none() {
        // Starts on the last missed day, or on the last one there is.
        let known = |n: &i32| (start..=today).contains(&Day(first.0 + n));
        if let Some(n) = (0..days).rev().find(|n| w.is_missed(Day(first.0 + n))).or((0..days).rev().find(known)) {
            p.kit.set_focus(&format!("day{}", n + 1));
        }
    }
    let (sy, sm, _) = start.ymd();
    let (ty, tm, _) = today.ymd();
    for (n, (id, ok, to)) in [("month.prev", (year, month) > (sy, sm), before), ("month.next", (year, month) < (ty, tm), next)].into_iter().enumerate() {
        let tip = p.t(id);
        let why = (!ok).then(|| p.t("month.end"));
        let at = Rect::from_min_size(pos2(left + n as f32 * 70.0, r.top()), vec2(60.0, 60.0));
        let hit = p.at(at, |p| {
            p.tip(tip).disabled(why).item(id, at.size(), |pen, rect, st| {
                skin::slab(pen, rect, if st.focused { PLUM_HOT } else { PLUM }, INK, PLUM_LIT);
                skin::aim(pen, rect, st);
                let d = skin::dot(pen.painter) * 1.5;
                let tip = rect.center() + vec2(d * if n == 0 { -2.0 } else { 2.0 }, 0.0);
                pen.icon(rect.shrink(18.0), if st.disabled { skin::DUSK } else { PAPER }, |q, _, c| skin::arrow(q, tip, d, n == 1, c));
            })
        });
        if hit {
            w.month = to;
        }
    }
    let shift = (first.0 + 4).rem_euclid(7);
    let mut picked = None;
    for n in 0..days {
        let day = Day(first.0 + n);
        let at = (n + shift) as usize;
        let place = Rect::from_min_size(
            pos2(left + (at % 7) as f32 * (cell.x + gap), r.top() + head + 40.0 + (at / 7) as f32 * (cell.y + gap)),
            cell,
        );
        let label = (n + 1).to_string();
        let played = w.save.daily.get(&day.to_string()).filter(|m| m.done()).cloned();
        let known = day >= start && day <= today;
        if !known {
            p.draw(&format!("off{n}"), false, |pen| {
                pen.plate(place, 0.0, PLUM, egui::Stroke::NONE);
                pen.text(place.left_top() + vec2(12.0, 8.0), Align2::LEFT_TOP, &label, skin::small(pen.painter), Color32::from_rgb(168, 140, 172));
            });
            continue;
        }
        let missed = w.is_missed(day);
        let hit = p.at(place, |p| {
            p.item(&format!("day{}", n + 1), cell, |pen, rect, st| {
                // A missed day is still a mound of earth; a played one shows the points.
                let fill = if missed { Color32::from_rgb(150, 98, 60) } else { PLUM };
                skin::slab(pen, rect, if st.focused && !missed { PLUM_HOT } else { fill }, INK, if missed { SUN } else { PLUM_LIT });
                skin::aim(pen, rect, st);
                let letters = skin::small(pen.painter);
                if missed && !small {
                    art(pen, w, "m_archive", pos2(rect.right() - 60.0, rect.center().y), 2.0);
                }
                pen.text(rect.left_top() + vec2(12.0, 6.0), Align2::LEFT_TOP, &label, letters.clone(), PAPER);
                if let Some(m) = &played {
                    pen.text(rect.right_bottom() - vec2(12.0, 6.0), Align2::RIGHT_BOTTOM, m.points(), if small { letters } else { skin::body(pen.painter) }, SUN);
                }
            })
        });
        if hit {
            picked = Some(day);
        }
    }
    if let Some(day) = picked {
        w.play(p.kit, if day == today { Mode::Daily(day) } else { archive_mode(w, day) }, false);
    }
}

/// A day played on time stays a daily match; the others are of the archive.
fn archive_mode(w: &World, day: Day) -> Mode {
    match w.save.daily.get(&day.to_string()) {
        Some(m) => m.mode.clone(),
        None => Mode::Archive(day),
    }
}

pub fn finds(p: &mut Page, w: &mut World) {
    let title = p.t("finds");
    let mut r = header(p, &title, if w.finds_tab == 0 { 1500.0 } else { 2100.0 });
    let labels = [p.t("finds.numbers"), p.t("finds.rare")];
    p.at(Rect::from_min_size(r.min, vec2(r.width(), 60.0)), |p| p.tabs("finds", &labels, &mut w.finds_tab));
    r.min.y += 84.0;
    if w.finds_tab == 0 { books(p, w, r) } else { rare(p, w, r) }
}

fn books(p: &mut Page, w: &World, r: Rect) {
    let wide = r.width().min(1500.0);
    let (now, best) = (w.save.streak(w.today), w.save.best_streak());
    let row = [(p.t("finds.streak"), now.to_string()), (p.t("finds.streak.best"), best.to_string())];
    numbers(p, "streak", Rect::from_min_size(r.min, vec2(wide.min(900.0), 110.0)), &row);
    let columns = [0.0, 0.52, 0.7, 0.86];
    let heads = [p.t("finds.mode"), p.t("finds.matches"), p.t("finds.best"), p.t("finds.mean")];
    let top = r.top() + 136.0;
    let bar = 14.0 + 8.0;
    let x = |k: usize, rect: Rect| if k == 0 { rect.left() + 24.0 } else { rect.left() + rect.width() * (columns[k] + 0.12) };
    let line = Rect::from_min_size(pos2(r.left() + 14.0, top), vec2(wide - 28.0 - bar, 34.0));
    p.draw("heads", false, |pen| {
        for (k, h) in heads.iter().enumerate() {
            pen.text(pos2(x(k, line), line.center().y), if k == 0 { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER }, h, skin::small(pen.painter), SOFT);
        }
    });
    let mut rows: Vec<(String, String)> = [("diario", "book.diario"), ("arquivo", "book.arquivo"), ("livre", "book.livre")].map(|(k, t)| (k.to_owned(), p.t(t))).into();
    let turned = p.t("book.avesso");
    rows.push(("livre:avesso".into(), format!("{}, {turned}", p.t("book.livre"))));
    for k in w.bank.packs.iter().filter(|k| k.info.id != GENERAL) {
        rows.push((format!("pacote:{}", k.info.id), k.info.name.clone()));
        rows.push((format!("pacote:{}:avesso", k.info.id), format!("{}, {turned}", k.info.name)));
    }
    let endless = p.t("endless");
    for k in &w.bank.packs {
        let name = if k.info.id == GENERAL { p.t("general") } else { k.info.name.clone() };
        rows.push((Mode::Endless(k.info.id.clone()).book(false), format!("{endless}: {name}")));
    }
    // What was never played would only push down what was.
    rows.retain(|(book, _)| !book.contains(':') || w.save.books.contains_key(book));
    let window = Rect::from_min_max(pos2(r.left(), line.bottom() + 8.0), pos2(r.left() + wide, r.bottom()));
    p.at(window, |p| {
        p.list("books", window.height(), |p| {
            p.ui.spacing_mut().item_spacing.y = 10.0;
            p.space(8.0);
            for (n, (book, name)) in rows.iter().enumerate() {
                let b = w.save.books.get(book).copied().unwrap_or_default();
                p.row(|p| {
                    p.space(14.0);
                    p.item(&format!("book{n}"), vec2(line.width(), 56.0), |pen, rect, st| {
                        skin::slab(pen, rect, if st.focused { PLUM_HOT } else { PLUM }, INK, PLUM_LIT);
                        skin::aim(pen, rect, st);
                        let small = skin::small(pen.painter);
                        let c = if b.matches == 0 { Color32::from_rgb(178, 150, 184) } else { PAPER };
                        let name = cut(pen, name, &small, rect.width() * 0.48);
                        pen.text(pos2(x(0, rect), rect.center().y), Align2::LEFT_CENTER, name, small.clone(), c);
                        for (k, v) in [b.matches, b.best, b.mean()].into_iter().enumerate() {
                            pen.text(pos2(x(k + 1, rect), rect.center().y), Align2::RIGHT_CENTER, v, small.clone(), if k == 1 && b.matches > 0 { SUN } else { c });
                        }
                    });
                });
            }
        });
    });
}

fn rare(p: &mut Page, w: &World, r: Rect) {
    if w.save.rare.is_empty() {
        let text = p.t("finds.none");
        p.at(Rect::from_min_size(r.min, vec2(r.width().min(1100.0), 120.0)), |p| p.status(&text, false, false));
        return;
    }
    let small = w.save.options.scale > 1.3;
    let middle = r.left() + r.width() * if small { 0.5 } else { 0.46 };
    let window = Rect::from_min_max(r.min, pos2(middle - 30.0, r.bottom()));
    let mut open = 0;
    p.at(window, |p| {
        p.list("rare", window.height(), |p| {
            p.ui.spacing_mut().item_spacing.y = 12.0;
            p.space(8.0);
            let wide = p.ui.available_width() - 30.0;
            for (n, x) in w.save.rare.iter().enumerate() {
                let id = format!("rare{n}");
                if p.kit.focus() == Some(id.as_str()) {
                    open = n;
                }
                p.row(|p| {
                    p.space(14.0);
                    p.item(&id, vec2(wide, 76.0), |pen, rect, st| {
                        skin::slab(pen, rect, if st.focused { PLUM_HOT } else { PLUM }, INK, PLUM_LIT);
                        skin::aim(pen, rect, st);
                        art(pen, w, TIER_ART[tier_art(x.points, false, false)], pos2(rect.left() + 42.0, rect.center().y), 1.0);
                        let body = skin::body(pen.painter);
                        let name = cut(pen, &x.name, &body, wide - 180.0);
                        pen.text(pos2(rect.left() + 84.0, rect.center().y), Align2::LEFT_CENTER, name, body.clone(), PAPER);
                        pen.text(rect.right_center() - vec2(18.0, 0.0), Align2::RIGHT_CENTER, x.points, body, SUN);
                    });
                });
            }
        });
    });
    let x = &w.save.rare[open.min(w.save.rare.len() - 1)];
    let what = w.bank.question(&x.question).and_then(|q| q.answers.iter().find(|a| a.name == x.name)).map(|a| a.what.clone()).unwrap_or_default();
    let place = if x.of == 0 { p.t(if x.place == 0 { "place.own" } else { "place.word" }) } else { p.kit.texts.fill("place", &[&x.place.to_string(), &x.of.to_string()]) };
    let day = p.kit.texts.fill("finds.day", &[&x.day.long(), &x.day.ymd().0.to_string()]);
    let tier = p.t(&format!("tier.{}", x.points));
    let paper = Rect::from_min_max(pos2(middle, r.top()), r.max);
    p.draw("find", false, |pen| {
        skin::slab(pen, paper, PAPER, INK, Color32::WHITE);
        let pad = if small { 18.0 } else { 44.0 };
        let wide = paper.width() - pad * 2.0;
        let mut y = paper.top() + pad;
        if !small {
            let hole = Rect::from_min_size(paper.min + vec2(pad, pad), vec2(300.0, 300.0));
            pen.plate(hole, 0.0, INK, egui::Stroke::NONE);
            art(pen, w, super::play::TIER_BIG[tier_art(x.points, false, false)], hole.center(), 3.0);
            y = hole.bottom() + 30.0;
        }
        let faded = Color32::from_rgb(112, 58, 92);
        let (body, letters) = (skin::body(pen.painter), skin::small(pen.painter));
        let title = if small { body.clone() } else { skin::big(pen.painter) };
        for (t, f, c) in [(&x.name, title, INK), (&tier, body, skin::WINE), (&what, letters.clone(), INK), (&x.text, letters.clone(), faded), (&place, letters.clone(), faded), (&day, letters, faded)] {
            if !t.is_empty() && y < paper.bottom() - 40.0 {
                y = pen.wrapped(Rect::from_min_size(pos2(paper.left() + pad, y), vec2(wide, 300.0)), t, f, c).bottom() + 10.0;
            }
        }
    });
}

pub fn options(p: &mut Page, w: &mut World) {
    let title = p.t("options");
    let mut r = header(p, &title, 1300.0);
    let labels = ["options.game", "options.sound", "options.screen", "options.about"].map(|k| p.t(k));
    p.at(Rect::from_min_size(r.min, vec2(r.width(), 60.0)), |p| p.tabs("options", &labels, &mut w.tab));
    r.min.y += 84.0;
    let mut o = w.save.options.clone();
    let tab = w.tab;
    let mut asked = false;
    if tab == 0 {
        r.max.y -= 90.0;
    }
    p.at(r, |p| {
        p.list("options", r.height(), |p| {
            p.ui.spacing_mut().item_spacing.y = 18.0;
            p.space(8.0);
            let wide = p.ui.available_width() - 30.0;
            let line = |p: &mut Page, add: &mut dyn FnMut(&mut Page)| {
                p.row(|p| {
                    p.space(14.0);
                    p.width(wide);
                    add(p);
                })
            };
            let t = |p: &Page, k: &str| p.t(k);
            match tab {
                0 => {
                    let (label, tip) = (t(p, "clock"), t(p, "clock.tip"));
                    let names = [0, 1, 2].map(|n| p.t(&format!("clock.{n}")));
                    let mut n = o.clock as usize;
                    line(p, &mut |p| {
                        p.tip(tip.clone()).choice("clock", &label, &mut n, &names);
                    });
                    o.clock = [Clock::Normal, Clock::Long, Clock::Off][n];
                    let (label, tip) = (t(p, "calm"), t(p, "calm.tip"));
                    line(p, &mut |p| {
                        p.tip(tip.clone()).toggle("calm", &label, &mut o.calm);
                    });
                }
                1 => {
                    let percent = |v: f32| format!("{:.0}%", v * 100.0);
                    for (id, v) in [("master", &mut o.master), ("music", &mut o.music), ("effects", &mut o.effects)] {
                        let label = p.t(id);
                        line(p, &mut |p| {
                            p.slider(id, &label, v, 0.0..=1.0, 0.05, percent);
                        });
                    }
                }
                2 => {
                    let label = t(p, "fullscreen");
                    line(p, &mut |p| {
                        p.toggle("fullscreen", &label, &mut o.fullscreen);
                    });
                    let label = t(p, "scale");
                    line(p, &mut |p| {
                        let names: Vec<String> = SCALES.iter().map(|s| format!("{:.0}%", s * 100.0)).collect();
                        let mut n = SCALES.iter().position(|s| (s - o.scale).abs() < 0.01).unwrap_or(2);
                        if p.choice("scale", &label, &mut n, &names) {
                            o.scale = SCALES[n];
                        }
                    });
                    let label = t(p, "limit");
                    let names: Vec<String> = (0..LIMITS.len()).map(|n| p.t(&format!("limit.{n}"))).collect();
                    line(p, &mut |p| {
                        p.choice("limit", &label, &mut o.limit, &names);
                    });
                }
                _ => {
                    let busy = matches!(w.news, News::Checking | News::Installing);
                    let label = match &w.news {
                        News::Found(r) => p.kit.texts.fill("update.found", &[&r.version]),
                        News::Checking => p.t("update.checking"),
                        News::Installing => p.t("update.installing"),
                        _ => p.t("update.check"),
                    };
                    line(p, &mut |p| asked = p.width(760.0).disabled(busy.then(|| label.clone())).button("update", &label));
                    let news = match &w.news {
                        News::None => p.t("update.none"),
                        News::Failed(e) => p.t(match e {
                            update::Error::Offline | update::Error::Refused => "update.offline",
                            update::Error::NotFound => "update.notfound",
                            update::Error::Broken => "update.broken",
                            update::Error::CannotReplace => "update.replace",
                        }),
                        _ => String::new(),
                    };
                    let rows = [p.kit.texts.fill("about.version", &[update::VERSION]), news, p.t("about.made"), p.t("about.sources")];
                    let room = Rect::from_min_size(p.ui.cursor().min + vec2(14.0, 10.0), vec2(wide, 400.0));
                    p.draw("about", false, |pen| {
                        let small = skin::small(pen.painter);
                        let mut y = room.top();
                        for (n, t) in rows.iter().enumerate().filter(|(_, t)| !t.is_empty()) {
                            y = pen.wrapped(Rect::from_min_size(pos2(room.left(), y), vec2(room.width(), 200.0)), t, small.clone(), if n == 1 { FOCUS } else { PAPER }).bottom() + 12.0;
                        }
                    });
                }
            }
            p.space(if tab == 0 { 0.0 } else { 80.0 });
        });
    });
    if tab == 0 {
        // Its own line: floating, it would cover the next option.
        p.at(Rect::from_min_size(pos2(r.left() + 14.0, r.bottom() + 8.0), vec2(r.width() - 28.0, 70.0)), |p| p.tip_here(70.0));
    }
    if asked {
        if matches!(w.news, News::Found(_)) { w.install() } else { w.look_for_update() }
    }
    if o != w.save.options {
        w.save.options = o;
        w.write();
    }
}

pub const SCALES: [f32; 7] = [0.8, 0.9, 1.0, 1.25, 1.5, 1.75, 2.0];
