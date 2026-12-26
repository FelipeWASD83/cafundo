//! The drawings: the world, the sky and the sprites, made by `tools/art/world.py` and built into the program.
//! The drawings of a pack come from its own folder.

use std::collections::HashMap;
use std::path::Path;

use egui::{Color32, ColorImage, Rect, pos2};

pub const WIDE: usize = 1024;
/// Rows of ground of one answer of 100 points.
pub const LAYER: usize = 360;

pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Color32>,
    pub glow: Vec<u8>,
}

pub struct Art {
    pub world: Vec<Color32>,
    pub glow: Vec<u8>,
    pub sky: Vec<Color32>,
    pub rows: usize,
    pub sprites: HashMap<String, Sprite>,
}

fn colors(bytes: &[u8]) -> Option<(usize, usize, Vec<Color32>)> {
    let i = image::load_from_memory(bytes).ok()?.to_rgba8();
    let px = i.pixels().map(|p| Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3])).collect();
    Some((i.width() as usize, i.height() as usize, px))
}

fn light(bytes: &[u8]) -> Vec<u8> {
    image::load_from_memory(bytes).map(|i| i.to_luma8().into_raw()).unwrap_or_default()
}

impl Art {
    pub fn new() -> Art {
        let (_, rows, world) = colors(include_bytes!("../../../assets/art/world.png")).expect("built in");
        let (_, _, sky) = colors(include_bytes!("../../../assets/art/sky.png")).expect("built in");
        let glow = light(include_bytes!("../../../assets/art/glow.png"));
        let (sheet_w, _, sheet) = colors(include_bytes!("../../../assets/art/sprites.png")).expect("built in");
        let sheet_glow = light(include_bytes!("../../../assets/art/sprites-glow.png"));
        let spots: HashMap<String, [usize; 4]> = serde_json::from_slice(include_bytes!("../../../assets/art/sprites.json")).expect("built in");
        let sprites = spots
            .into_iter()
            .map(|(name, [x, y, w, h])| {
                let rows = (y..y + h).flat_map(|r| r * sheet_w + x..r * sheet_w + x + w);
                let (px, glow) = rows.map(|i| (sheet[i], sheet_glow[i])).unzip();
                (name, Sprite { w, h, px, glow })
            })
            .collect();
        Art { world, glow, sky, rows, sprites }
    }

    /// Drawings of a pack, named `id/file`. A folder without them is fine: the game has a mark of its own for it.
    pub fn read_pack(&mut self, id: &str, folder: &Path) {
        for file in std::fs::read_dir(folder.join("arte")).into_iter().flatten().flatten() {
            let path = file.path();
            let (Some(name), true) = (path.file_stem().and_then(|n| n.to_str()), path.extension().is_some_and(|e| e == "png")) else { continue };
            if let Some((w, h, px)) = std::fs::read(&path).ok().and_then(|b| colors(&b)).filter(|(w, h, _)| *w <= 200 && *h <= 200) {
                self.sprites.insert(format!("{id}/{name}"), Sprite { w, h, glow: vec![0; w * h], px });
            }
        }
    }
}

/// Every sprite in one picture, for the interface.
pub struct Atlas {
    pub texture: egui::TextureHandle,
    /// Part of the picture and size in pixels of the drawing.
    spots: HashMap<String, (Rect, [f32; 2])>,
}

impl Atlas {
    pub fn new(ctx: &egui::Context, art: &Art) -> Atlas {
        let mut names: Vec<_> = art.sprites.iter().collect();
        names.sort_by_key(|(name, s)| (std::cmp::Reverse(s.h), name.as_str()));
        let (mut x, mut y, mut high, mut places) = (0, 0, 0, vec![]);
        for (name, s) in names {
            if x + s.w > WIDE {
                (x, y, high) = (0, y + high + 1, 0);
            }
            places.push((name, s, x, y));
            x += s.w + 1;
            high = high.max(s.h);
        }
        let size = [WIDE, y + high];
        let mut image = ColorImage::filled(size, Color32::TRANSPARENT);
        let mut spots = HashMap::new();
        for (name, s, x, y) in places {
            for r in 0..s.h {
                image.pixels_mut()[(y + r) * WIDE + x..][..s.w].copy_from_slice(&s.px[r * s.w..][..s.w]);
            }
            let [w, h] = size.map(|v| v as f32);
            let uv = Rect::from_min_max(pos2(x as f32 / w, y as f32 / h), pos2((x + s.w) as f32 / w, (y + s.h) as f32 / h));
            spots.insert(name.clone(), (uv, [s.w as f32, s.h as f32]));
        }
        Atlas { texture: ctx.load_texture("sprites", image, egui::TextureOptions::NEAREST), spots }
    }

    pub fn spot(&self, name: &str) -> Option<(Rect, [f32; 2])> {
        self.spots.get(name).copied()
    }
}
