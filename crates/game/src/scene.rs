//! The hole: one tall picture seen through a window of 360 rows, with Bolota in the middle. Everything here is in
//! pixels of the drawing; the interface is drawn later, on top, with the full size of the screen.

use cafundo_core::pick::Luck;
use egui::{Color32, ColorImage};

use crate::art::{Art, LAYER, WIDE};

pub const ROWS: usize = 360;
/// Rows of ground for one point.
pub const STEP: f32 = LAYER as f32 / 100.0;
const BOTTOM: f32 = 7.0 * LAYER as f32;
/// Rows around the place where the ground starts again.
const SEAM: i32 = 44;
/// Where Bolota digs, in the wide picture.
const TRACK: i32 = 300;
/// Row of the screen where the middle of Bolota stays during a match.
pub const EYE: f32 = 172.0;
/// Row of the screen where the ground starts on the first screen.
pub const YARD: f32 = 128.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Face {
    #[default]
    Calm,
    Wow,
    Joy,
    Meh,
    Dizzy,
    Side,
}

#[derive(Clone, Copy)]
struct Bit {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    color: Color32,
    size: i32,
    glows: bool,
}

/// A chamber of the ant farm of the first screen, in pixels of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The way down after an answer.
#[derive(Clone, Debug)]
struct Fall {
    from: f32,
    /// Seconds and points at each stop.
    stops: Vec<(f32, f32)>,
    t: f32,
    passed: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    /// Went through one more step of the scale without stopping there.
    Passed(usize),
    Landed,
}

pub struct Scene {
    pub w: usize,
    /// Points where Bolota is.
    pub depth: f32,
    pub inside_out: bool,
    /// The hole with no bottom: past the last ground the first ones come back, in colours of another place.
    pub endless: bool,
    /// Share of the lamp still there: it is the clock.
    pub lamp: f32,
    pub face: Face,
    pub calm: bool,
    /// 1 on the first screen, 0 during a match.
    pub home: f32,
    pub at_home: bool,
    /// 1 when a screen of text covers the yard: the picture goes down to where there is only ground.
    pub under: f32,
    pub below: bool,
    pub holes: Vec<Hole>,
    pub hot: Option<usize>,
    pub props: Vec<String>,
    /// Darkens everything, for the screens that are only text.
    pub dim: f32,
    pub time: f32,
    fall: Option<Fall>,
    bits: Vec<Bit>,
    luck: Luck,
    shake: f32,
    hop: f32,
    roll: f32,
    camera: f32,
    burrow: (Vec<Hole>, usize, Vec<u8>),
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

fn blend(a: Color32, b: Color32, k: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// The broken border between the last ground and the first one that comes back, one height for each column. It is the same for
/// every row of every frame, and working it out in each pixel cost a third of the frame.
static EDGES: std::sync::OnceLock<Vec<i32>> = std::sync::OnceLock::new();

fn edges() -> Vec<i32> {
    (0..WIDE as i32).map(|c| ((c as f32 * 0.049).sin() * 5.0 + (c as f32 * 0.123).sin() * 4.0) as i32 + rough(c / 5)).collect()
}

/// A colour with part of another one, `k` of 256.
fn stained(p: Color32, to: [u8; 3], k: u32) -> Color32 {
    let mix = |a: u8, b: u8| ((a as u32 * (256 - k) + b as u32 * k) >> 8) as u8;
    Color32::from_rgb(mix(p.r(), to[0]), mix(p.g(), to[1]), mix(p.b(), to[2]))
}

/// Order of the 4 x 4 pattern used to make things vanish without leaving the pixels.
fn weave(x: usize, y: usize) -> f32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (M[(y & 3) * 4 + (x & 3)] as f32 + 0.5) / 16.0
}

fn rough(n: i32) -> i32 {
    let v = (n as u32).wrapping_mul(0x9E37_79B1);
    ((v >> 13) % 5) as i32 - 2
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            w: 860,
            depth: 0.0,
            inside_out: false,
            endless: false,
            lamp: 1.0,
            face: Face::Calm,
            calm: false,
            home: 1.0,
            at_home: true,
            under: 0.0,
            below: false,
            holes: vec![],
            hot: None,
            props: vec![],
            dim: 0.0,
            time: 0.0,
            fall: None,
            bits: vec![],
            luck: Luck(7),
            shake: 0.0,
            hop: 0.0,
            roll: 0.0,
            camera: -YARD,
            burrow: (vec![], 0, vec![]),
        }
    }

    /// Row of the world where Bolota is.
    fn row(&self) -> f32 {
        if self.endless {
            return self.depth * STEP;
        }
        let y = self.depth.clamp(0.0, 700.0) * STEP;
        if self.inside_out { BOTTOM - y } else { y }
    }

    /// Column of the screen where Bolota is during a match.
    pub fn column(&self) -> f32 {
        if self.w > 760 { 178.0 } else { 88.0 }
    }

    /// Starts to dig. `points` is what the answer was worth; a trap promises more than it gives.
    pub fn dig(&mut self, points: u32, trap: bool) {
        let p = points as f32;
        let mut stops = vec![];
        let marks: &[f32] = if self.inside_out { &[6.0, 22.0, 44.0, 72.0, 100.0] } else { &[10.0, 30.0, 60.0, 85.0, 100.0] };
        let mut t = if self.calm { 0.0 } else { 0.32 };
        if trap {
            t += 0.55;
            stops.push((t, 29.0));
            t += 0.35;
            stops.push((t, p));
        } else {
            for (n, m) in marks.iter().filter(|m| **m < p).chain([&p]).enumerate() {
                t += if self.calm { 0.12 } else { 0.3 + 0.045 * n as f32 };
                stops.push((t, *m));
            }
        }
        self.face = Face::Wow;
        self.fall = Some(Fall { from: self.depth, stops, t: 0.0, passed: 0 });
    }

    pub fn is_digging(&self) -> bool {
        self.fall.is_some()
    }

    /// Straight to where the way ends.
    pub fn skip(&mut self) {
        if let Some(f) = &mut self.fall {
            f.t = f.stops.last().map_or(0.0, |s| s.0);
        }
    }

    pub fn jolt(&mut self, strength: f32) {
        if !self.calm {
            self.shake = self.shake.max(strength);
        }
    }

    pub fn hop(&mut self) {
        self.hop = 1.0;
    }

    pub fn update(&mut self, dt: f32) -> Vec<Beat> {
        self.time += dt;
        let mut beats = vec![];
        let up = if self.inside_out { -1.0 } else { 1.0 };
        if let Some(mut f) = self.fall.take() {
            f.t += dt;
            let base = f.stops.iter().take_while(|s| s.0 <= f.t).count();
            let (t0, p0) = if base == 0 { (if self.calm { 0.0 } else { 0.32 }, 0.0) } else { f.stops[base - 1] };
            let over = base == f.stops.len();
            let p = if over {
                p0
            } else {
                let (t1, p1) = f.stops[base];
                p0 + (p1 - p0) * ease((f.t - t0) / (t1 - t0).max(0.01))
            };
            self.depth = f.from + p;
            self.roll += dt * 16.0;
            while f.passed < base {
                f.passed += 1;
                if f.passed < f.stops.len() {
                    beats.push(Beat::Passed(f.passed - 1));
                    self.jolt(0.35);
                }
            }
            if f.t > 0.32 && !self.calm {
                for _ in 0..3 {
                    let (a, b, c) = (self.luck.unit(), self.luck.unit(), self.luck.unit());
                    self.throw((a - 0.5) * 60.0, up * 34.0, (b - 0.5) * 130.0, -up * (40.0 + c * 120.0), 0.7, None, false);
                }
            }
            if over {
                beats.push(Beat::Landed);
                self.jolt(1.0);
            } else {
                self.fall = Some(f);
            }
        }
        self.shake = (self.shake - dt * 3.2).max(0.0);
        self.hop = (self.hop - dt * 3.0).max(0.0);
        let goal = if self.at_home { 1.0 } else { 0.0 };
        self.home = if self.calm { goal } else { self.home + (goal - self.home).clamp(-dt * 2.4, dt * 2.4) };
        let h = self.home * self.home * (3.0 - 2.0 * self.home);
        let goal = if self.below { 1.0 } else { 0.0 };
        self.under = if self.calm { goal } else { self.under + (goal - self.under).clamp(-dt * 3.2, dt * 3.2) };
        let u = self.under * self.under * (3.0 - 2.0 * self.under);
        self.camera = (-YARD + (YARD + 60.0) * u) * h + (self.row() - EYE) * (1.0 - h);
        for b in &mut self.bits {
            b.life -= dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.vy += if b.glows { 0.0 } else { 260.0 * dt };
        }
        self.bits.retain(|b| b.life > 0.0);
        beats
    }

    /// `x` and `y` from the middle of Bolota.
    #[allow(clippy::too_many_arguments)]
    fn throw(&mut self, x: f32, y: f32, vx: f32, vy: f32, life: f32, color: Option<Color32>, glows: bool) {
        let shade = [Color32::from_rgb(200, 140, 90), Color32::from_rgb(120, 74, 56), Color32::from_rgb(240, 190, 130)];
        let color = color.unwrap_or(shade[self.luck.below(3)]);
        let size = 1 + self.luck.below(3) as i32;
        self.bits.push(Bit { x: TRACK as f32 + x, y: self.row() + y, vx, vy, life, color, size, glows });
    }

    /// Sparks around Bolota, in the colour of what was found.
    pub fn burst(&mut self, count: usize, color: Color32) {
        if self.calm {
            return;
        }
        for n in 0..count {
            let a = n as f32 / count as f32 * std::f32::consts::TAU;
            let v = 60.0 + self.luck.unit() * 110.0;
            let life = 0.5 + self.luck.unit() * 0.9;
            self.throw(a.cos() * 40.0, a.sin() * 36.0, a.cos() * v, a.sin() * v, life, Some(color), true);
        }
    }

    pub fn draw(&mut self, art: &Art, out: &mut ColorImage) {
        let w = self.w;
        if out.resolution() != [w, ROWS] {
            *out = ColorImage::filled([w, ROWS], Color32::BLACK);
        }
        let mut glow = vec![0u8; w * ROWS];
        let shake = if self.shake > 0.0 { ((self.time * 61.0).sin() * self.shake * 4.0).round() } else { 0.0 };
        let top = (self.camera + shake).round() as i32;
        let left = TRACK - self.column() as i32;
        for y in 0..ROWS {
            let d = y as i32 + top;
            if self.endless && d >= BOTTOM as i32 - SEAM {
                self.beyond(art, out, &mut glow, y, d, left);
                continue;
            }
            let (source, light, row) = if d < 0 { (&art.sky, false, (ROWS as i32 + d).max(0)) } else { (&art.world, true, d.min(art.rows as i32 - 1)) };
            let row = row as usize * WIDE;
            for x in 0..w {
                let i = row + (x as i32 + left).rem_euclid(WIDE as i32) as usize;
                out.pixels_mut()[y * w + x] = source[i];
                glow[y * w + x] = if light { art.glow[i] } else { 255 };
            }
        }
        self.yard(art, out, &mut glow, top);
        self.shaft(out, top);
        for (n, name) in self.props.iter().enumerate() {
            // Buried a little off the way, one at each fifth of the hole.
            let lap = if self.endless { (top.max(0) / (BOTTOM as i32)) * BOTTOM as i32 } else { 0 };
            for turn in 0..if self.endless { 8 } else { 4 } {
                let (Some(s), k) = (art.sprites.get(name), n + turn * self.props.len()) else { continue };
                let y = 70 + lap + k as i32 * (BOTTOM as i32 - 160) / (self.props.len() as i32 * 4) - top;
                let x = self.column() as i32 + if k % 2 == 0 { 96 + (k as i32 * 53) % 90 } else { -110 - (k as i32 * 37) % 50 };
                stamp(out, &mut glow, s, x, y, false);
            }
        }
        self.dark(out, &glow, top);
        self.bolota(art, out, &mut glow, top);
        for b in &self.bits {
            let (x, y) = (b.x as i32 - left, b.y as i32 - top);
            let size = if b.life < 0.2 { 1 } else { b.size };
            for (dx, dy) in (0..size).flat_map(|a| (0..size).map(move |b| (a, b))) {
                if (0..w as i32).contains(&(x + dx)) && (0..ROWS as i32).contains(&(y + dy)) {
                    out.pixels_mut()[(y + dy) as usize * w + (x + dx) as usize] = b.color;
                }
            }
        }
        self.dig_holes(out, top);
        if self.dim > 0.0 {
            for p in out.pixels_mut() {
                *p = blend(*p, Color32::from_rgb(22, 9, 32), self.dim);
            }
        }
    }

    /// One row of the ground after the last one drawn. The way starts again after the yard, which there is only one of.
    fn beyond(&self, art: &Art, out: &mut ColorImage, glow: &mut [u8], y: usize, d: i32, left: i32) {
        const YARD_END: i32 = LAYER as i32;
        // The very last rows are the grass of the other side.
        const GRASS: i32 = 30;
        let round = BOTTOM as i32 - YARD_END;
        let far = d - YARD_END + SEAM;
        let (near, lap) = (far.rem_euclid(round) - SEAM, far.div_euclid(round));
        let w = self.w;
        let edges = EDGES.get_or_init(edges);
        for x in 0..w {
            let column = (x as i32 + left).rem_euclid(WIDE as i32) as usize;
            let edge = edges[column];
            let above = near < edge;
            // What is left of the last ground goes on as in a mirror, for the few rows where it passes its own end.
            let row = if !above { YARD_END + near.max(0) } else { BOTTOM as i32 - GRASS - (near + GRASS).abs() };
            let i = row as usize * WIDE + column;
            let p = if (edge..edge + 2).contains(&near) { Color32::from_rgb(30, 12, 24) } else { art.world[i] };
            let [r, g, b, _] = p.to_array();
            out.pixels_mut()[y * w + x] = match (lap - i32::from(above)).rem_euclid(4) {
                0 => p,
                1 => stained(p, [b, r, g], 205),
                2 => stained(p, [g, b, r], 205),
                _ => stained(p, [b, g, r], 230),
            };
            glow[y * w + x] = art.glow[i];
        }
    }

    /// What stands on the grass, and the clouds that pass.
    fn yard(&self, art: &Art, out: &mut ColorImage, glow: &mut [u8], top: i32) {
        let g = -top;
        if g < -10 {
            return;
        }
        let w = self.w as i32;
        let drift = |speed: f32, at: f32, size: i32| ((self.time * if self.calm { 0.0 } else { speed } + at * w as f32) as i32).rem_euclid(w + size) - size;
        let mut put = |name: &str, x: i32, y: i32| {
            if let Some(s) = art.sprites.get(name) {
                stamp(out, glow, s, x, y, false);
            }
        };
        put("sun", w - 120, g - 120);
        put("cloud", drift(3.0, 0.16, 90), g - 108);
        put("cloud_small", drift(5.0, 0.7, 60), g - 78);
        put("cloud", drift(2.0, 0.86, 90), g - 62);
        put("watertank", w - 62, g - 70);
        put("house", w - 176, g - 90);
        put("clothes", w - 300, g - 47);
        // In a match Bolota stands where the hen walks.
        if self.home > 0.5 {
            put("hen", 150 + ((self.time * 0.7).sin() * 9.0) as i32, g - 21);
        }
        put("ipe", 14, g - 112);
    }

    /// The dug way, from where the match started to Bolota.
    fn shaft(&self, out: &mut ColorImage, top: i32) {
        if self.home > 0.5 {
            return;
        }
        let here = self.row() as i32;
        let (a, b) = if self.inside_out { (here, BOTTOM as i32 + 6) } else { (-4, here) };
        let (w, middle) = (self.w, self.column() as i32);
        for y in (a - top).max(0)..(b - top).min(ROWS as i32) {
            let edge = rough((y + top).div_euclid(4));
            for x in middle - 50 + edge..middle + 50 + edge {
                let side = (x - middle - edge).abs();
                let p = &mut out.pixels_mut()[y as usize * w + x as usize];
                *p = if side > 47 { Color32::from_rgb(30, 12, 24) } else { blend(*p, Color32::from_rgb(38, 14, 36), if side > 43 { 0.82 } else { 0.68 }) };
            }
        }
    }

    /// The night of the ground, open around the lamp. On the way back home the day comes from above instead.
    fn dark(&self, out: &mut ColorImage, glow: &[u8], top: i32) {
        let away = 1.0 - self.home;
        if away <= 0.0 {
            return;
        }
        let (w, cx, cy) = (self.w, self.column(), self.row() - top as f32);
        let deep = (self.row() / 700.0).clamp(0.0, 1.0);
        let most = if self.inside_out { 0.5 * deep } else { 0.12 + 0.7 * deep } * away;
        let flicker = if self.calm || self.lamp > 0.2 { 0.0 } else { (self.time * 23.0).sin() * 5.0 };
        let r = 120.0 + 330.0 * self.lamp + flicker;
        let night = Color32::from_rgb(14, 6, 30);
        let day = Color32::from_rgb(255, 214, 130);
        for y in 0..ROWS {
            let dy = y as f32 - cy;
            // A beam from the mouth of the hole, wider and stronger near the surface.
            let beam = if self.inside_out { (1.0 - (y as f32 + top as f32) / BOTTOM).clamp(0.0, 1.0) } else { 0.0 };
            for x in 0..w {
                let i = y * w + x;
                let dx = x as f32 - cx;
                let far = (((dx * dx + dy * dy).sqrt() / r - 0.7) / 0.7).clamp(0.0, 1.0);
                let k = ((far * 5.0 + weave(x, y) * 0.9).floor() / 5.0).min(1.0) * most * (1.0 - glow[i] as f32 / 255.0);
                if k > 0.0 {
                    out.pixels_mut()[i] = blend(out.pixels_mut()[i], night, k);
                }
                if beam > 0.0 && y as f32 + (top as f32) > 0.0 {
                    let half = 60.0 + beam * 200.0;
                    let inside = (1.0 - dx.abs() / half).clamp(0.0, 1.0);
                    let k = ((inside * 4.0 + weave(x, y) * 0.8).floor() / 4.0).min(1.0) * (0.10 + beam * 0.30) * away;
                    out.pixels_mut()[i] = blend(out.pixels_mut()[i], day, k);
                }
            }
        }
    }

    fn bolota(&self, art: &Art, out: &mut ColorImage, glow: &mut [u8], top: i32) {
        if self.home > 0.5 {
            return;
        }
        let digging = self.fall.as_ref().is_some_and(|f| f.t > 0.22);
        let crouch = self.fall.as_ref().filter(|f| f.t <= 0.22).map_or(0.0, |f| (f.t / 0.22 * std::f32::consts::PI).sin() * 14.0);
        let blink = (self.time % 3.7) < 0.12;
        let name = if digging {
            format!("ball_{}_big", self.roll as usize % 8)
        } else {
            let face = match self.face {
                Face::Calm if blink => "blink",
                Face::Calm => "calm",
                Face::Wow => "wow",
                Face::Joy => "joy",
                Face::Meh => "meh",
                Face::Dizzy => "dizzy",
                Face::Side => "side",
            };
            format!("bolota_{face}_big")
        };
        let Some(s) = art.sprites.get(&name) else { return };
        let breath = if self.calm || digging { 0.0 } else { (self.time * 2.4).sin().round() };
        let hop = (self.hop * std::f32::consts::PI).sin() * 16.0 + crouch;
        let y = self.row() - top as f32 - s.h as f32 / 2.0 - hop + breath;
        stamp(out, glow, s, self.column() as i32 - s.w as i32 / 2, y as i32, false);
    }

    /// Chambers and tunnels of the first screen. The shape is only worked out again when the places change.
    fn dig_holes(&mut self, out: &mut ColorImage, top: i32) {
        if self.home <= 0.0 || self.holes.is_empty() {
            return;
        }
        let w = self.w;
        if self.burrow.0 != self.holes || self.burrow.1 != w {
            self.burrow = (self.holes.clone(), w, burrow(&self.holes, w));
        }
        let lift = -(YARD as i32) - top;
        for y in 0..ROWS {
            let from = y as i32 - lift;
            if !(0..ROWS as i32).contains(&from) {
                continue;
            }
            for x in 0..w {
                let v = self.burrow.2[from as usize * w + x];
                if v == 0 || weave(x, y) > self.home * (1.0 - self.under) {
                    continue;
                }
                let hot = self.hot == Some((v >> 2) as usize);
                out.pixels_mut()[y * w + x] = match v & 3 {
                    1 if hot => Color32::from_rgb(47, 211, 181),
                    1 => Color32::from_rgb(208, 138, 88),
                    2 if hot => Color32::from_rgb(47, 211, 181),
                    2 => Color32::from_rgb(30, 12, 24),
                    _ if hot => Color32::from_rgb(84, 38, 60),
                    _ => Color32::from_rgb(52, 24, 38),
                };
            }
        }
    }
}

/// For each pixel, the part of the chamber (1 lit border, 2 dark border, 3 inside) and which chamber it is.
fn burrow(holes: &[Hole], w: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * ROWS];
    let Some(main) = holes.first() else { return out };
    // Tunnels first, from the big chamber to the others.
    for h in &holes[1..] {
        let (a, b) = ((main.x + main.w / 2.0, main.y + main.h / 2.0), (h.x + h.w / 2.0, h.y + h.h / 2.0));
        let long = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt().max(1.0);
        for n in 0..long as usize {
            let t = n as f32 / long;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + (t * 9.0).sin() * 2.0);
            for (dx, dy) in (-8..9).flat_map(|p| (-8..11).map(move |q| (p, q))) {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if dx * dx + dy.min(0).pow(2) + (dy - 3).max(0).pow(2) > 56 || !(0..w as i32).contains(&px) || !(0..ROWS as i32).contains(&py) {
                    continue;
                }
                let p = &mut out[py as usize * w + px as usize];
                let inner = dx * dx + dy * dy <= 40;
                if inner { *p = 63 << 2 | 3 } else if *p == 0 { *p = 63 << 2 | if dy > 5 { 1 } else { 2 } }
            }
        }
    }
    for (n, h) in holes.iter().enumerate() {
        let (cx, cy) = (h.x + h.w / 2.0, h.y + h.h / 2.0);
        for y in (h.y as i32 - 6).max(0)..((h.y + h.h) as i32 + 8).min(ROWS as i32) {
            for x in (h.x as i32 - 6).max(0)..((h.x + h.w) as i32 + 6).min(w as i32) {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                let turn = dy.atan2(dx);
                let wobble = 2.2 * (turn * 7.0 + n as f32).sin() + 1.4 * (turn * 13.0 + n as f32 * 2.0).sin();
                // Distance to a box with very round corners.
                let round = (h.w.min(h.h) * 0.42).min(34.0);
                let edge = |dy: f32| {
                    let (qx, qy) = (dx.abs() - h.w / 2.0 + round, dy.abs() - h.h / 2.0 + round);
                    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - round + wobble
                };
                let part = if edge(dy) < -3.0 { 3 } else if edge(dy) < 0.0 { 2 } else if edge(dy - 3.0) < 0.0 { 1 } else { continue };
                out[y as usize * w + x as usize] = (n as u8) << 2 | part;
            }
        }
    }
    out
}

fn stamp(out: &mut ColorImage, glow: &mut [u8], s: &crate::art::Sprite, x: i32, y: i32, flip: bool) {
    let w = out.resolution()[0] as i32;
    for r in 0..s.h as i32 {
        if !(0..ROWS as i32).contains(&(y + r)) {
            continue;
        }
        for c in 0..s.w as i32 {
            let from = (r * s.w as i32 + if flip { s.w as i32 - 1 - c } else { c }) as usize;
            if s.px[from].a() < 128 || !(0..w).contains(&(x + c)) {
                continue;
            }
            let to = ((y + r) * w + x + c) as usize;
            out.pixels_mut()[to] = s.px[from];
            glow[to] = glow[to].max(s.glow[from]);
        }
    }
}
