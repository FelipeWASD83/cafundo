//! Screens. Units are pixels of a screen with 1080 rows, times the size chosen by the player.

mod lists;
mod menu;
mod play;
mod result;
mod sheet;
pub mod skin;

use egui::{Color32, Rect, Vec2, pos2, vec2};
use game_ui_kit::{Page, Pen};

use crate::game::World;

/// Colour of each step, and of the trap.
pub const TIER_COLORS: [Color32; 6] = [
    Color32::from_rgb(190, 172, 160),
    Color32::from_rgb(232, 164, 80),
    Color32::from_rgb(236, 214, 160),
    Color32::from_rgb(200, 150, 255),
    Color32::from_rgb(111, 240, 208),
    Color32::from_rgb(255, 215, 90),
];
pub const TIER_ART: [&str; 6] = ["tier_10", "tier_30", "tier_60", "tier_85", "tier_100", "tier_15"];

pub fn draw(p: &mut Page, w: &mut World) {
    if w.bank.packs.is_empty() {
        let text = format!("Não achei as perguntas. {}", w.problem.clone().unwrap_or_default());
        p.status(&text, false, true);
        return;
    }
    match p.screen().as_str() {
        "menu" => menu::draw(p, w),
        "play" => play::draw(p, w),
        "result" => result::draw(p, w),
        "contest" => result::contest(p, w),
        "tier" => result::tier(p, w),
        "pause" => lists::pause(p, w),
        "pack" => lists::pack(p, w),
        "packs" => lists::packs(p, w),
        "reverse" => lists::reverse(p, w),
        "endless" => lists::endless(p, w),
        "archive" => lists::archive(p, w),
        "finds" => lists::finds(p, w),
        "options" => lists::options(p, w),
        "sheet" => sheet::draw(p, w),
        _ => {}
    }
    // Last of all, so that whoever arrives starts on the content and not on the way out.
    if let Some(at) = p.ui.data(|d| d.get_temp::<Rect>(egui::Id::unique("way back"))) {
        p.ui.data_mut(|d| d.remove::<Rect>(egui::Id::unique("way back")));
        let label = p.t("back");
        p.at(at, |p| {
            p.width(at.width()).back(&label);
        });
    }
}

/// The way back home finds the things of the house instead.
pub const HOME_ART: [&str; 5] = ["rev_0", "rev_1", "rev_2", "rev_3", "rev_4"];

/// Name of the drawing of a step.
pub fn piece(step: usize, inside_out: bool) -> &'static str {
    if inside_out && step < 5 { HOME_ART[step] } else { TIER_ART[step] }
}

/// A drawing with its middle at `at` and `k` units for each pixel, returned as the place it took.
pub fn art(pen: &mut Pen, w: &World, name: &str, at: egui::Pos2, k: f32) -> Rect {
    let ppp = pen.painter.pixels_per_point();
    let k = (k * ppp).round().max(1.0) / ppp;
    let Some((atlas, (uv, size))) = w.atlas.as_ref().and_then(|a| a.spot(name).map(|s| (a, s))) else { return Rect::from_center_size(at, Vec2::ZERO) };
    let snap = |v: f32| (v * ppp).round() / ppp;
    let r = Rect::from_center_size(at, vec2(size[0], size[1]) * k);
    let r = Rect::from_min_size(pos2(snap(r.left()), snap(r.top())), r.size());
    pen.sprite(r, atlas.texture.id(), uv, Color32::WHITE);
    r
}

/// Picture of a step of the scale, or of the trap.
pub fn tier_art(points: u32, inside_out: bool, trap: bool) -> usize {
    if trap { 5 } else { cafundo_core::score::step(points, inside_out) }
}

/// Column of the content on the screens that are lists: wide, but never so wide that a row is hard to follow.
pub fn sheet_rect(page: &Page, most: f32) -> Rect {
    let all = page.ui.max_rect();
    let side = (all.width() * 0.05).max(40.0);
    let width = (all.width() - side * 2.0).min(most);
    Rect::from_center_size(all.center(), vec2(width, all.height() - 64.0))
}

/// Title of a screen with its way back, and the room left under it.
pub fn header(p: &mut Page, title: &str, most: f32) -> Rect {
    let r = sheet_rect(p, most);
    let top = Rect::from_min_size(r.min, vec2(r.width(), 70.0));
    let back = Rect::from_min_size(pos2(r.right() - 200.0, r.top()), vec2(200.0, 64.0));
    p.ui.data_mut(|d| d.insert_temp(egui::Id::unique("way back"), back));
    p.draw("title", false, |pen| {
        pen.text(top.left_center(), egui::Align2::LEFT_CENTER, title, skin::big(pen.painter), skin::PAPER);
    });
    Rect::from_min_max(pos2(r.left(), top.bottom() + 26.0), r.max)
}
