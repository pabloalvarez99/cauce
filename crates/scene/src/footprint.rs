//! Terrain and satellite footprint of an event that has no computation yet. The
//! rules are those of Chañaral 2015; see SCORING.md.

use std::fs;
use std::path::Path;

use crate::io::{self, Result};
use crate::{Frame, observed, towns};

/// The window of SCORING.md, on the grid of `scripts/prepare.py` (`FOOTPRINTS`).
const COPIAPO: Frame = Frame {
    nx: 500,
    ny: 300,
    cell: 30.0,
    west: 363_210.0,
    north: 6_974_970.0,
};

pub fn build(region: &Path, work: &Path, out: &Path) -> Result<()> {
    let cells = COPIAPO.nx * COPIAPO.ny;
    let bed = io::f32s(&work.join("scene_dem.bin"), cells)?;
    let (dem, flow, _) = towns::drainage(&towns::REGION, region)?;
    let upstream = flow.accumulate(&vec![1.0; dem.data.len()]);
    let above = crate::above_drainage(&towns::REGION, &dem, &flow, &upstream);
    let height: Vec<f64> = (0..cells)
        .map(|k| {
            let (e, north) = COPIAPO.centre(k);
            towns::REGION.index(e, north).map_or(0.0, |r| above[r])
        })
        .collect();
    let sea: Vec<bool> = bed.iter().map(|&z| z <= 0.0).collect();
    let mut seen = observed::change(
        work,
        "20150220_LC08",
        &[
            "20150409_LC08",
            "20150425_LC08",
            "20150503_LE07",
            "20150924_LE07",
        ],
        &height,
        &sea,
    )?;
    for (m, steep) in seen.mask.iter_mut().zip(crate::steep_cells(&COPIAPO, &bed)) {
        if steep {
            *m = observed::UNKNOWN;
        }
    }
    crate::write_terrain(out, &bed)?;
    crate::write_height(out, &COPIAPO, &towns::REGION, &bed, &flow, &dem, &upstream)?;
    fs::write(out.join("observed.u8"), &seen.mask)?;
    let count = |v: u8| seen.mask.iter().filter(|&&m| m == v).count();
    println!(
        "observed: {} changed, {} unchanged, {} unseen; thresholds {:?}",
        count(1),
        count(0),
        count(observed::UNKNOWN),
        seen.threshold
    );
    Ok(())
}
