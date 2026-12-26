//! Sounds made by code, with no file: small square and triangle voices, like an old cartridge.
//! Photos and tests never create a [`Sound`], so they never touch the speakers.

use std::f32::consts::TAU;
use std::sync::Arc;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Frame, Tween};

pub const RATE: u32 = 44_100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fx {
    Move,
    Confirm,
    Back,
    Change,
    Denied,
    Notice,
    Key,
    Start,
    Refused,
    Asked,
    /// The answer was taken and Bolota jumps in.
    Jump,
    /// One more step of the scale went by.
    Pass(u8),
    /// Stopped: 0 to 4 are the steps, 5 is the trap.
    Land(u8),
    TimeOut,
    /// One of the last seconds.
    Tick,
    End,
}

pub const ALL: [Fx; 25] = [
    Fx::Move, Fx::Confirm, Fx::Back, Fx::Change, Fx::Denied, Fx::Notice, Fx::Key, Fx::Start, Fx::Refused, Fx::Asked, Fx::Jump,
    Fx::Pass(0), Fx::Pass(1), Fx::Pass(2), Fx::Pass(3), Fx::Pass(4),
    Fx::Land(0), Fx::Land(1), Fx::Land(2), Fx::Land(3), Fx::Land(4), Fx::Land(5), Fx::TimeOut, Fx::Tick, Fx::End,
];

fn hiss(n: usize) -> f32 {
    let mut v = (n as u32).wrapping_mul(0x9E37_79B1) ^ 0x5bd1_e995;
    v = (v ^ (v >> 15)).wrapping_mul(0x85EB_CA6B);
    (v >> 8) as f32 / 8_388_608.0 - 1.0
}

fn note(n: f32) -> f32 {
    440.0 * 2f32.powf((n - 69.0) / 12.0)
}

/// Voices. All of them lose their highest part, so that nothing hurts in a headphone.
#[derive(Clone, Copy)]
enum Voice {
    Square,
    Triangle,
    /// Struck metal or glass.
    Bell,
    Wood,
}

fn wave(voice: Voice, f: f32, t: f32) -> f32 {
    let p = TAU * f * t;
    match voice {
        Voice::Square => (0..7).map(|k| (k * 2 + 1) as f32).filter(|k| f * k < 7000.0).map(|k| (p * k).sin() / k).sum::<f32>() * 0.62,
        Voice::Triangle => p.sin() - (p * 3.0).sin() / 9.0 + (p * 5.0).sin() / 25.0,
        Voice::Bell => 0.6 * p.sin() + 0.3 * (p * 2.76).sin() * (-t * 9.0).exp() + 0.16 * (p * 5.4).sin() * (-t * 16.0).exp(),
        Voice::Wood => p.sin() * (-t * 14.0).exp() + 0.4 * (p * 3.9).sin() * (-t * 40.0).exp(),
    }
}

struct Tape(Vec<f32>);

impl Tape {
    fn new(seconds: f32) -> Tape {
        Tape(vec![0.0; (seconds * RATE as f32) as usize])
    }

    /// A note that starts at `at`, fades with `decay` and ends before the tape does.
    fn play(&mut self, voice: Voice, at: f32, n: f32, long: f32, loud: f32, decay: f32) -> &mut Tape {
        let start = (at * RATE as f32) as usize;
        for k in 0..(long * RATE as f32) as usize {
            let t = k as f32 / RATE as f32;
            let shape = (t * 500.0).min(1.0) * (-t * decay).exp() * ((long - t) * 60.0).clamp(0.0, 1.0);
            if let Some(s) = self.0.get_mut(start + k) {
                *s += wave(voice, note(n), t) * shape * loud;
            }
        }
        self
    }

    fn slide(&mut self, voice: Voice, at: f32, from: f32, to: f32, long: f32, loud: f32) -> &mut Tape {
        let start = (at * RATE as f32) as usize;
        let mut phase = 0.0;
        for k in 0..(long * RATE as f32) as usize {
            let t = k as f32 / RATE as f32;
            phase += note(from + (to - from) * t / long) / RATE as f32;
            if let Some(s) = self.0.get_mut(start + k) {
                *s += wave(voice, 1.0, phase) * loud * (t * 300.0).min(1.0) * ((long - t) * 40.0).clamp(0.0, 1.0);
            }
        }
        self
    }

    /// Loose earth: noise with little treble.
    fn dirt(&mut self, at: f32, long: f32, loud: f32, open: f32) -> &mut Tape {
        let start = (at * RATE as f32) as usize;
        let mut soft = 0.0;
        for k in 0..(long * RATE as f32) as usize {
            let t = k as f32 / RATE as f32;
            soft += (hiss(k + start) - soft) * open;
            if let Some(s) = self.0.get_mut(start + k) {
                *s += soft * loud * (t * 200.0).min(1.0) * (-t * 6.0 / long).exp() * ((long - t) * 60.0).clamp(0.0, 1.0);
            }
        }
        self
    }

    fn end(&mut self) -> Vec<f32> {
        let mut out = std::mem::take(&mut self.0);
        let peak = out.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        if peak > 0.95 {
            out.iter_mut().for_each(|v| *v *= 0.95 / peak);
        }
        out
    }
}

pub fn effect(fx: Fx) -> Vec<f32> {
    use Voice::{Bell, Square, Triangle, Wood};
    match fx {
        Fx::Move => Tape::new(0.08).play(Wood, 0.0, 74.0, 0.07, 0.35, 20.0).end(),
        Fx::Confirm => Tape::new(0.18).play(Square, 0.0, 64.0, 0.06, 0.3, 8.0).play(Square, 0.055, 71.0, 0.11, 0.3, 14.0).end(),
        Fx::Back => Tape::new(0.18).play(Square, 0.0, 67.0, 0.06, 0.28, 8.0).play(Square, 0.055, 60.0, 0.11, 0.28, 14.0).end(),
        Fx::Change => Tape::new(0.09).play(Square, 0.0, 72.0, 0.08, 0.25, 22.0).end(),
        Fx::Denied => Tape::new(0.24).play(Square, 0.0, 48.0, 0.09, 0.32, 6.0).play(Square, 0.11, 45.0, 0.12, 0.32, 8.0).end(),
        Fx::Notice => Tape::new(0.5).play(Bell, 0.0, 76.0, 0.48, 0.4, 7.0).end(),
        Fx::Key => Tape::new(0.05).play(Wood, 0.0, 82.0, 0.045, 0.22, 40.0).end(),
        Fx::Start => Tape::new(0.42).play(Square, 0.0, 67.0, 0.09, 0.3, 5.0).play(Square, 0.1, 72.0, 0.09, 0.3, 5.0).play(Square, 0.2, 79.0, 0.2, 0.32, 9.0).end(),
        Fx::Refused => Tape::new(0.2).dirt(0.0, 0.12, 0.8, 0.12).play(Triangle, 0.0, 46.0, 0.16, 0.5, 12.0).end(),
        Fx::Asked => Tape::new(0.4).play(Triangle, 0.0, 69.0, 0.12, 0.45, 5.0).play(Triangle, 0.13, 74.0, 0.24, 0.45, 8.0).end(),
        Fx::Jump => Tape::new(0.5).slide(Triangle, 0.0, 55.0, 79.0, 0.2, 0.45).dirt(0.24, 0.25, 1.1, 0.16).end(),
        Fx::Pass(n) => {
            let up = [60.0, 64.0, 67.0, 72.0, 76.0][n as usize % 5];
            Tape::new(0.24).dirt(0.0, 0.2, 0.7, 0.2).play(Square, 0.0, up, 0.18, 0.34, 11.0).play(Triangle, 0.0, up - 12.0, 0.2, 0.3, 9.0).end()
        }
        // Pebble: a dull knock and a little shrug.
        Fx::Land(0) => Tape::new(0.5).dirt(0.0, 0.2, 1.0, 0.1).play(Wood, 0.0, 48.0, 0.3, 0.8, 5.0).play(Triangle, 0.2, 55.0, 0.24, 0.35, 9.0).end(),
        // Old coin: two notes that fall on a hard floor.
        Fx::Land(1) => Tape::new(0.8).play(Bell, 0.0, 79.0, 0.3, 0.4, 7.0).play(Bell, 0.09, 84.0, 0.7, 0.42, 6.0).end(),
        // Fossil: a wooden scale.
        Fx::Land(2) => {
            let mut t = Tape::new(1.0);
            for (n, k) in [60.0, 64.0, 67.0, 72.0].iter().enumerate() {
                t.play(Wood, n as f32 * 0.09, *k, 0.5, 0.7, 3.0).play(Triangle, n as f32 * 0.09, *k, 0.4, 0.25, 7.0);
            }
            t.end()
        }
        // Crystal: glass that goes up and stays in the air.
        Fx::Land(3) => {
            let mut t = Tape::new(1.7);
            for (n, k) in [72.0, 76.0, 79.0, 83.0, 88.0].iter().enumerate() {
                t.play(Bell, n as f32 * 0.075, *k, 1.3, 0.26, 3.2);
            }
            t.end()
        }
        // Relic: a small fanfare over a chord.
        Fx::Land(4) => {
            let mut t = Tape::new(2.6);
            for (at, k, long) in [(0.0, 67.0, 0.14), (0.15, 67.0, 0.07), (0.23, 67.0, 0.07), (0.31, 72.0, 0.3), (0.62, 76.0, 0.14), (0.77, 79.0, 1.4)] {
                t.play(Square, at, k, long, 0.3, 1.4).play(Square, at, k - 5.0, long, 0.14, 1.4);
            }
            for (n, k) in [48.0, 55.0, 64.0, 84.0, 91.0, 96.0].iter().enumerate() {
                t.play(if n < 3 { Triangle } else { Bell }, 0.77 + if n < 3 { 0.0 } else { n as f32 * 0.09 }, *k, 1.2, 0.2, 2.0);
            }
            t.end()
        }
        // Fool's gold: the promise and the slip.
        Fx::Land(5) => Tape::new(1.2).play(Bell, 0.0, 84.0, 0.25, 0.35, 9.0).slide(Square, 0.2, 62.0, 58.0, 0.22, 0.25).slide(Square, 0.45, 60.0, 56.0, 0.22, 0.25).slide(Square, 0.7, 58.0, 48.0, 0.42, 0.25).end(),
        Fx::Land(_) => Tape::new(0.1).end(),
        Fx::TimeOut => Tape::new(0.9).dirt(0.0, 0.7, 0.6, 0.5).slide(Triangle, 0.05, 57.0, 43.0, 0.7, 0.4).end(),
        Fx::Tick => Tape::new(0.09).play(Wood, 0.0, 66.0, 0.08, 0.4, 16.0).end(),
        Fx::End => {
            let mut t = Tape::new(1.9);
            for (n, k) in [60.0, 64.0, 67.0, 72.0, 67.0, 72.0, 76.0].iter().enumerate() {
                t.play(Square, n as f32 * 0.13, *k, if n == 6 { 0.9 } else { 0.14 }, 0.25, 2.0).play(Triangle, n as f32 * 0.13, k - 12.0, 0.3, 0.3, 4.0);
            }
            t.end()
        }
    }
}

/// A slow baião: low drum, triangle and a short flute, over eight bars. Inside out, the tune climbs where it fell and
/// everything sits higher.
pub fn music(inside_out: bool) -> Vec<f32> {
    let step = 60.0 / 92.0 / 4.0;
    let bars = 8;
    let n = (bars as f32 * 16.0 * step * RATE as f32) as usize;
    let mut t = Tape(vec![0.0; n + RATE as usize * 3]);
    let shift = if inside_out { 5.0 } else { 0.0 };
    // Mixolydian, the scale of the fifes of the Northeast.
    let roots = [45.0, 45.0, 43.0, 45.0, 50.0, 50.0, 52.0, 45.0];
    let tune: [&[(usize, f32, f32)]; 8] = [
        &[(0, 69.0, 3.0), (3, 73.0, 1.0), (4, 76.0, 4.0), (10, 78.0, 2.0), (12, 76.0, 4.0)],
        &[(0, 73.0, 3.0), (3, 74.0, 1.0), (4, 73.0, 2.0), (6, 71.0, 2.0), (8, 69.0, 6.0)],
        &[(0, 67.0, 3.0), (3, 71.0, 1.0), (4, 74.0, 4.0), (10, 76.0, 2.0), (12, 74.0, 4.0)],
        &[(0, 73.0, 2.0), (2, 71.0, 2.0), (4, 69.0, 8.0)],
        &[(2, 74.0, 2.0), (4, 78.0, 3.0), (7, 76.0, 1.0), (8, 74.0, 4.0), (12, 73.0, 2.0), (14, 74.0, 2.0)],
        &[(0, 78.0, 4.0), (6, 81.0, 2.0), (8, 78.0, 6.0)],
        &[(0, 76.0, 3.0), (3, 74.0, 1.0), (4, 71.0, 4.0), (8, 73.0, 2.0), (10, 74.0, 2.0), (12, 76.0, 4.0)],
        &[(0, 73.0, 3.0), (3, 71.0, 1.0), (4, 69.0, 8.0)],
    ];
    for bar in 0..bars {
        let at = |s: usize| (bar * 16 + s) as f32 * step;
        let root = roots[bar] + shift;
        for s in [0, 3, 8, 11] {
            t.play(Voice::Triangle, at(s), root - if s % 8 == 0 { 12.0 } else { 5.0 }, step * 3.0, if s == 0 { 0.36 } else { 0.24 }, 5.0);
        }
        for s in [4, 7, 12, 15] {
            t.play(Voice::Wood, at(s), 78.0, 0.06, 0.05, 20.0);
        }
        for (k, s) in [2, 6, 10, 14].into_iter().enumerate() {
            let third = if root as i32 % 12 == 4 { 3.0 } else { 4.0 };
            for up in [12.0, 12.0 + third, 19.0] {
                t.play(Voice::Triangle, at(s) + k as f32 * 0.002, root + up, step * 1.6, 0.055, 9.0);
            }
        }
        for (s, k, long) in tune[if inside_out { bars - 1 - bar } else { bar }] {
            // Breathes: the tune rests in one turn of every two phrases.
            if bar % 4 != 3 || *s < 6 {
                t.play(Voice::Square, at(*s), k + shift, long * step * 0.95, 0.085, 1.6);
                t.play(Voice::Square, at(*s) + step * 1.5, k + shift, long * step * 0.9, 0.024, 2.4);
            }
        }
    }
    // The tail falls over the beginning, so the turn has no gap.
    let mut out = t.0;
    for k in n..out.len() {
        out[k - n] += out[k];
    }
    out.truncate(n);
    out
}

fn data(samples: Vec<f32>) -> StaticSoundData {
    let frames: Arc<[Frame]> = samples.into_iter().map(|v| Frame::from_mono(v.clamp(-1.0, 1.0))).collect();
    StaticSoundData { sample_rate: RATE, frames, settings: StaticSoundSettings::default(), slice: None }
}

fn loud(v: f32) -> Decibels {
    if v < 0.004 { Decibels::SILENCE } else { Decibels(20.0 * v.log10()) }
}

pub struct Sound {
    manager: AudioManager<DefaultBackend>,
    effects: Vec<StaticSoundData>,
    loops: Option<[StaticSoundHandle; 2]>,
    pub master: f32,
    pub fx: f32,
    pub music: f32,
    pub inside_out: bool,
    set: [f32; 2],
}

impl Sound {
    /// None when the computer has no way to play.
    pub fn new() -> Option<Self> {
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok()?;
        let effects = ALL.iter().map(|fx| data(effect(*fx))).collect();
        let mut start = |samples| manager.play(data(samples).loop_region(0.0..).volume(Decibels::SILENCE)).ok();
        let loops = match (start(music(false)), start(music(true))) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        };
        Some(Self { manager, effects, loops, master: 0.8, fx: 0.8, music: 0.5, inside_out: false, set: [-1.0; 2] })
    }

    pub fn play(&mut self, fx: Fx) {
        if let Some(n) = ALL.iter().position(|f| *f == fx) {
            let _ = self.manager.play(self.effects[n].clone().volume(loud(self.master * self.fx * 0.7)));
        }
    }

    pub fn update(&mut self) {
        let on = self.master * self.music * 0.8;
        let wanted = if self.inside_out { [0.0, on] } else { [on, 0.0] };
        let Some(loops) = &mut self.loops else { return };
        for k in 0..2 {
            if (wanted[k] - self.set[k]).abs() > 0.004 {
                self.set[k] = wanted[k];
                loops[k].set_volume(loud(wanted[k]), Tween { duration: std::time::Duration::from_millis(600), ..Default::default() });
            }
        }
    }
}
