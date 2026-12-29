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

/// Backscatter below this is smooth open water (VV, after a 3×3 mean), dB.
const WATER_DB: f64 = -15.0;
/// ... and it must have dropped at least this much to be new water, dB.
const DROP_DB: f64 = 3.0;

/// VV backscatter in dB, averaged over 3×3 cells in linear power to tame
/// speckle. `None` where the pass did not cover the whole neighbourhood.
fn radar(work: &Path, date: &str, nx: usize, cells: usize) -> Result<Vec<Option<f64>>> {
    let raw = io::f32s(&work.join(format!("sat_{date}_S1A_vv.bin")), cells)?;
    let ny = cells / nx;
    Ok((0..cells)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let mut sum = 0.0;
            let mut count = 0;
            for y in j.saturating_sub(1)..=(j + 1).min(ny - 1) {
                for x in i.saturating_sub(1)..=(i + 1).min(nx - 1) {
                    let v = raw[y * nx + x];
                    if v <= 0.0 {
                        return None;
                    }
                    sum += v;
                    count += 1;
                }
            }
            Some(10.0 * (sum / f64::from(count)).log10())
        })
        .collect())
}

/// Open water in the radar image `after` that was not there in `before`
/// (Sentinel-1, dates as yyyymmdd). Cells already dark before (the river, ponds)
/// and `hidden` cells (steep ground, sea) count as not observed.
pub fn new_water(
    work: &Path,
    before: &str,
    after: &str,
    nx: usize,
    hidden: &[bool],
) -> Result<Vec<u8>> {
    let cells = hidden.len();
    let pre = radar(work, before, nx, cells)?;
    let post = radar(work, after, nx, cells)?;
    Ok((0..cells)
        .map(|k| match (pre[k], post[k]) {
            (Some(a), Some(b)) if !hidden[k] && a >= WATER_DB => {
                u8::from(b < WATER_DB && a - b >= DROP_DB)
            }
            _ => UNKNOWN,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Six columns of backscatter, one value each, three rows.
    fn image(dir: &Path, date: &str, columns: [f32; 6]) {
        let bytes: Vec<u8> = (0..18).flat_map(|k| columns[k % 6].to_le_bytes()).collect();
        std::fs::write(dir.join(format!("sat_{date}_S1A_vv.bin")), bytes).unwrap();
    }

    #[test]
    fn only_new_dark_water_counts() {
        let dir = std::env::temp_dir().join(format!("cauce-radar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Linear power: 0.1 is -10 dB (land), 0.01 is -20 dB (water).
        image(&dir, "1", [0.1, 0.1, 0.1, 0.01, 0.01, 0.01]);
        image(&dir, "2", [0.01, 0.01, 0.01, 0.01, 0.01, -32768.0]);
        let mask = new_water(&dir, "1", "2", 6, &[false; 18]).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        // Middle row: new water, water already there, and outside the pass.
        assert_eq!(mask[6 + 1], 1);
        assert_eq!(mask[6 + 4], UNKNOWN);
        assert_eq!(mask[6 + 5], UNKNOWN);
    }
}
