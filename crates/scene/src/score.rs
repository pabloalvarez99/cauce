//! Scores a finished run against the satellite footprint, as fixed in
//! SCORING.md before any score existed.

use std::path::Path;

use crate::io::{self, Result};
use crate::observed::UNKNOWN;

/// Drainage that counts as the river for the height methods, m2.
pub const RIVER_AREA_M2: f64 = 100.0e6;
/// Frames of a complete run.
const FRAMES: usize = 145;
/// The Licantén frame nearest the radar pass.
const RADAR_FRAME: usize = 143;

#[derive(Debug, Default, PartialEq)]
pub struct Score {
    pub hits: usize,
    pub misses: usize,
    pub false_alarms: usize,
    /// Flooded cells the satellite could not see; never scored.
    pub unseen: usize,
}

impl Score {
    fn hit_rate(&self) -> f64 {
        ratio(self.hits, self.hits + self.misses)
    }

    fn false_ratio(&self) -> f64 {
        ratio(self.false_alarms, self.hits + self.false_alarms)
    }

    pub fn csi(&self) -> f64 {
        ratio(self.hits, self.hits + self.misses + self.false_alarms)
    }
}

fn ratio(a: usize, b: usize) -> f64 {
    if b == 0 { 0.0 } else { a as f64 / b as f64 }
}

/// `observed` is 1, 0 or unknown; `land` excludes the sea.
pub fn score(wet: &[bool], observed: &[u8], land: &[bool]) -> Score {
    let mut s = Score::default();
    for ((&w, &o), &land) in wet.iter().zip(observed).zip(land) {
        match (land, o, w) {
            (false, ..) => {}
            (true, UNKNOWN, true) => s.unseen += 1,
            (true, 1, true) => s.hits += 1,
            (true, 1, false) => s.misses += 1,
            (true, 0, true) => s.false_alarms += 1,
            _ => {}
        }
    }
    s
}

/// The cells at most `limit` decimetres above the river.
fn below(height: &[u16], limit: u16) -> Vec<bool> {
    height.iter().map(|&h| h <= limit).collect()
}

/// The smallest height that floods at least as many scored cells as `count`.
pub fn equal_area(height: &[u16], observed: &[u8], land: &[bool], count: usize) -> u16 {
    let mut scored: Vec<u16> = (0..height.len())
        .filter(|&k| land[k] && observed[k] != UNKNOWN)
        .map(|k| height[k])
        .collect();
    scored.sort_unstable();
    match count.min(scored.len()) {
        0 => 0,
        n => scored[n - 1],
    }
}

struct Event {
    observed: Vec<u8>,
    height: Vec<u16>,
    land: Vec<bool>,
}

fn load(dir: &Path) -> Result<Event> {
    let observed = io::read(&dir.join("observed.u8"))?;
    let cells = observed.len();
    let height = io::u16s(&dir.join("height.u16"), cells)?;
    let terrain = io::u16s(&dir.join("terrain.u16"), cells)?;
    let json = String::from_utf8(io::read(&dir.join("scene.json"))?)?;
    let number = |key: &str| -> Result<f64> {
        let text = json.split(key).nth(1).ok_or("scene.json: missing field")?;
        let end = text.find([',', '}']).ok_or("scene.json: missing field")?;
        Ok(text[..end].trim().parse()?)
    };
    let (offset, scale) = (number("\"offset_m\":")?, number("\"scale_m\":")?);
    let land = terrain
        .iter()
        .map(|&v| offset + f64::from(v) * scale > 0.0)
        .collect();
    Ok(Event {
        observed,
        height,
        land,
    })
}

/// h, decimetres, with the best CSI on `event`, in steps of 0.5 m up to 30 m.
fn best_height(event: &Event) -> u16 {
    let csi = |h: u16| score(&below(&event.height, h), &event.observed, &event.land).csi();
    (0..=60)
        .map(|i| i * 5)
        .max_by(|&a, &b| csi(a).total_cmp(&csi(b)))
        .unwrap_or(0)
}

fn print(name: &str, s: &Score) {
    println!(
        "{name:<28} H {:>6} M {:>6} F {:>6} | hit rate {:.3} false alarm ratio {:.3} CSI {:.3} | flooded unseen {}",
        s.hits,
        s.misses,
        s.false_alarms,
        s.hit_rate(),
        s.false_ratio(),
        s.csi(),
        s.unseen
    );
}

pub fn run(dir: &Path, frames: &Path) -> Result<()> {
    let event = load(dir)?;
    let cells = event.observed.len();
    // The fitted height comes from the development event, next to this one.
    let development = load(&dir.join("../atacama-2015-chanaral"))?;
    let fitted = best_height(&development);
    let raw = io::read(frames)?;
    if raw.len() != FRAMES * cells {
        return Err(format!(
            "{}: not a complete run of {FRAMES} frames",
            frames.display()
        )
        .into());
    }
    let maximum: Vec<bool> = (0..cells)
        .map(|k| (0..FRAMES).any(|f| raw[f * cells + k] >= 1))
        .collect();
    let mut views = vec![("maximum footprint", maximum)];
    if dir.to_string_lossy().contains("licanten") {
        let frame = &raw[RADAR_FRAME * cells..(RADAR_FRAME + 1) * cells];
        views.insert(
            0,
            ("at the radar pass", frame.iter().map(|&c| c >= 1).collect()),
        );
    }
    let judge = |wet: &[bool]| score(wet, &event.observed, &event.land);
    for (view, wet) in views {
        println!("== {view}");
        let model = judge(&wet);
        let area = model.hits + model.false_alarms;
        let same = equal_area(&event.height, &event.observed, &event.land, area);
        let simple = judge(&below(&event.height, fitted));
        let equal = judge(&below(&event.height, same));
        print("model", &model);
        print(
            &format!("height <= {:.1} m (fitted)", f64::from(fitted) / 10.0),
            &simple,
        );
        print(
            &format!("height <= {:.1} m (equal area)", f64::from(same) / 10.0),
            &equal,
        );
        print("empty map", &judge(&vec![false; cells]));
        print("all flooded", &judge(&vec![true; cells]));
        let won = model.csi() > simple.csi() && model.csi() > equal.csi();
        println!(
            "verdict: {}",
            if won {
                "the model beats both simple methods"
            } else {
                "the simple method wins"
            }
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_what_the_satellite_saw() {
        let wet = [true, true, true, false, true, false];
        let observed = [1, 0, UNKNOWN, 1, 1, 0];
        let land = [true, true, true, true, false, true];
        let s = score(&wet, &observed, &land);
        assert_eq!(
            s,
            Score {
                hits: 1,
                misses: 1,
                false_alarms: 1,
                unseen: 1
            }
        );
        assert!((s.csi() - 1.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn equal_area_ignores_the_footprint_and_unseen_cells() {
        let height = [50, 10, 0, 30, 20];
        let observed = [0, 1, UNKNOWN, 0, 1];
        let land = [true; 5];
        let h = equal_area(&height, &observed, &land, 2);
        assert_eq!(h, 20);
        let flooded = score(&below(&height, h), &observed, &land);
        assert_eq!(flooded.hits + flooded.false_alarms, 2);
    }
}
