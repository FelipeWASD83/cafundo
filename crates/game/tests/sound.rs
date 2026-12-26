//! The sounds are only computed here, never played.

use cafundo::sound::{ALL, effect, music};

#[test]
fn every_sound_is_clean() {
    let mut all: Vec<(String, Vec<f32>, bool)> = ALL.iter().map(|f| (format!("{f:?}"), effect(*f), false)).collect();
    all.extend([("music".into(), music(false), true), ("music inside out".into(), music(true), true)]);
    for (name, s, loops) in all {
        let peak = s.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        println!("{name}: {:.2} s, peak {peak:.2}", s.len() as f32 / 44_100.0);
        assert!(s.iter().all(|v| v.is_finite()), "{name} has broken samples");
        assert!((0.05..=1.0).contains(&peak), "{name}: peak {peak}");
        if loops {
            let usual = s.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
            assert!((s[0] - s[s.len() - 1]).abs() <= usual, "{name} clicks where it repeats");
        } else {
            assert!(s[s.len() - 1].abs() < 0.06, "{name} is cut at the end");
        }
    }
}
