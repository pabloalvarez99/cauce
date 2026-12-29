//! Where the ground changed between Landsat images taken before and after.
//!
//! The mud left by a desert flood stays for months. A cell is marked when its
//! reflectance changed more than all but 1 % of the ground that no flood could
//! have reached, in at least half of the clear images taken afterwards.

use std::path::Path;

use crate::io::{self, Result};

const BANDS: [&str; 4] = ["green", "red", "nir08", "swir16"];
/// Cells this far above the nearest drainage are taken as never flooded, m.
const SAFE_HEIGHT_M: f64 = 30.0;
const FALSE_ALARM_RATE: f64 = 0.01;
/// Fill, dilated cloud, cirrus, cloud, cloud shadow.
const UNCLEAR: u16 = 0b1_1111;

pub const UNKNOWN: u8 = 255;

struct Image {
    bands: Vec<Vec<f64>>,
    clear: Vec<bool>,
}

fn load(work: &Path, stem: &str, cells: usize) -> Result<Image> {
    let qa = io::u16s(&work.join(format!("sat_{stem}_qa_pixel.bin")), cells)?;
    let mut bands = Vec::new();
    let mut clear: Vec<bool> = qa.iter().map(|q| q & UNCLEAR == 0).collect();
    for band in BANDS {
        let raw = io::u16s(&work.join(format!("sat_{stem}_{band}.bin")), cells)?;
        for (c, &v) in clear.iter_mut().zip(&raw) {
            *c &= v > 0;
        }
        // Landsat Collection 2 surface reflectance scaling.
        bands.push(
            raw.iter()
                .map(|&v| f64::from(v) * 0.000_027_5 - 0.2)
                .collect(),
        );
    }
    Ok(Image { bands, clear })
}

fn median(mut v: Vec<f64>) -> f64 {
    let mid = v.len() / 2;
    *v.select_nth_unstable_by(mid, f64::total_cmp).1
}

pub struct Observed {
    pub mask: Vec<u8>,
    pub threshold: Vec<f64>,
}

/// `height` is each cell's height above the nearest drainage; `sea` cells are
/// never observed.
pub fn change(
    work: &Path,
    before: &str,
    after: &[&str],
    height: &[f64],
    sea: &[bool],
) -> Result<Observed> {
    let cells = height.len();
    let pre = load(work, before, cells)?;
    let mut votes = vec![0u32; cells];
    let mut looks = vec![0u32; cells];
    let mut thresholds = Vec::new();
    for stem in after {
        let post = load(work, stem, cells)?;
        let both: Vec<bool> = (0..cells)
            .map(|k| pre.clear[k] && post.clear[k] && !sea[k])
            .collect();
        let safe: Vec<usize> = (0..cells)
            .filter(|&k| both[k] && height[k] >= SAFE_HEIGHT_M)
            .collect();
        if safe.len() < 1000 {
            continue;
        }
        // Remove the overall brightness difference between the two dates.
        let offset: Vec<f64> = (0..BANDS.len())
            .map(|b| {
                median(
                    safe.iter()
                        .map(|&k| post.bands[b][k] - pre.bands[b][k])
                        .collect(),
                )
            })
            .collect();
        let size = |k: usize| {
            (0..BANDS.len())
                .map(|b| (post.bands[b][k] - pre.bands[b][k] - offset[b]).powi(2))
                .sum::<f64>()
                .sqrt()
        };
        let mut background: Vec<f64> = safe.iter().map(|&k| size(k)).collect();
        let at = ((background.len() - 1) as f64 * (1.0 - FALSE_ALARM_RATE)) as usize;
        let threshold = *background.select_nth_unstable_by(at, f64::total_cmp).1;
        thresholds.push(threshold);
        for k in (0..cells).filter(|&k| both[k]) {
            looks[k] += 1;
            votes[k] += u32::from(size(k) > threshold);
        }
    }
    let mask = (0..cells)
        .map(|k| {
            if looks[k] == 0 {
                UNKNOWN
            } else {
                u8::from(2 * votes[k] >= looks[k] && votes[k] > 0)
            }
        })
        .collect();
    Ok(Observed {
        mask,
        threshold: thresholds,
    })
}
