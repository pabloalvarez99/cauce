//! Runs a scene natively and writes the frames the page plays.
//!
//! Everything that decides a number is the page's own: the forcing is
//! [`cauce_bindings::Run`], heights pass through `f32` as the page decodes them and
//! the classes are those of `web/src/water.ts`.

#![cfg(not(target_arch = "wasm32"))]

use cauce_bindings::{Run, Series};
use cauce_shallow::{ENGINE, Edge, Edges, Params};
use serde_json::{Value, json};
use std::{error::Error, fs, io::Write, path::Path};

/// Frames after the first, over the whole event.
pub const FRAMES: usize = 144;

pub struct Scene {
    pub run: Run,
    pub cells: usize,
    pub duration_s: f64,
    film: Option<f64>,
}

impl Scene {
    /// `film` is off (`None`) in anything published: water shallower than this many
    /// metres is then held where it is, which is several times faster and changes
    /// the frames (see the README).
    pub fn load(dir: &Path, factor: f64, film: Option<f64>) -> Result<Self, Box<dyn Error>> {
        let text = fs::read(dir.join("scene.json"))?;
        let v: Value = serde_json::from_slice(&text)?;
        let number = |v: &Value, key: &str| {
            v[key]
                .as_f64()
                .ok_or_else(|| format!("scene: `{key}` must be a number"))
        };
        let index = |v: &Value, key: &str| {
            v[key]
                .as_u64()
                .map(|n| n as usize)
                .ok_or_else(|| format!("scene: `{key}` must be a whole number"))
        };
        let grid = &v["grid"];
        let (nx, ny) = (index(grid, "nx")?, index(grid, "ny")?);

        let terrain = &v["terrain"];
        let file = terrain["file"].as_str().ok_or("scene: terrain.file")?;
        let bytes = fs::read(dir.join(file))?;
        if bytes.len() != 2 * nx * ny {
            return Err("terrain has the wrong length".into());
        }
        let (offset, scale) = (number(terrain, "offset_m")?, number(terrain, "scale_m")?);
        let bed: Vec<f64> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| {
                let z = offset + f64::from(u16::from_le_bytes(*b)) * scale;
                f64::from(z as f32)
            })
            .collect();

        let edge = |side: &str| {
            if v["edges"][side] == "open" {
                Edge::Open
            } else {
                Edge::Wall
            }
        };
        let edges = Edges {
            north: edge("north"),
            south: edge("south"),
            west: edge("west"),
            east: edge("east"),
        };
        let mut run = Run::new(
            nx,
            ny,
            number(grid, "cell_m")?,
            &bed,
            edges,
            number(&v, "manning")?,
        )?;
        run.factor = factor;
        if let Some(dry) = film {
            run.solver.set_params(Params {
                dry,
                ..Params::default()
            });
        }

        let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
        let series = |points: &Value, key: &str| -> Result<Series, String> {
            let mut s = Series::default();
            for p in list(points) {
                s.push(number(&p, "t_s")?, number(&p, key)?);
            }
            Ok(s)
        };
        run.rain = series(&v["rain"], "mm_h")?;
        for inflow in list(&v["inflows"]) {
            let (col, row) = (index(&inflow, "col")?, index(&inflow, "row")?);
            if col >= nx || row >= ny {
                return Err("scene: inflow outside the grid".into());
            }
            run.inflows
                .push((row * nx + col, series(&inflow["series"], "m3_s")?));
        }

        Ok(Self {
            run,
            cells: nx * ny,
            duration_s: number(&v, "duration_s")?,
            film,
        })
    }
}

/// Depth classes of `web/src/water.ts`: below 0.1 m, then from 0.1, 0.5 and 1.5 m.
pub fn classify(depth: &[f64]) -> Vec<u8> {
    depth
        .iter()
        .map(|&d| {
            let d = f64::from(d as f32);
            u8::from(d >= 0.1) + u8::from(d >= 0.5) + u8::from(d >= 1.5)
        })
        .collect()
}

/// Appends to `out` one byte per cell for t = 0 and for each of the first `count`
/// frames, calling `progress` after each, and writes `<out>.engine` to say what
/// computed them. An interrupted run leaves whole frames.
pub fn write_frames(
    scene: &mut Scene,
    out: &Path,
    count: usize,
    mut progress: impl FnMut(usize, &Run, &[u8]),
) -> Result<(), Box<dyn Error>> {
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir)?;
    }
    let note = json!({
        "engine": ENGINE,
        "factor": scene.run.factor,
        "film_m": scene.film,
    });
    let mut name = out.as_os_str().to_owned();
    name.push(".engine");
    fs::write(name, format!("{note}\n"))?;
    let mut file = fs::File::create(out)?;
    for i in 0..=count {
        scene
            .run
            .advance_to(scene.duration_s * i as f64 / FRAMES as f64)?;
        let classes = classify(scene.run.solver.depth());
        file.write_all(&classes)?;
        progress(i, &scene.run, &classes);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_match_the_page() {
        assert_eq!(
            classify(&[0.0, 0.099, 0.11, 0.5, 1.49, 1.5, 9.0]),
            [0, 0, 1, 2, 2, 3, 3]
        );
    }
}
