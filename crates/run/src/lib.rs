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

        // A list that is not there is not a scene without water.
        let list = |v: &Value, key: &str| {
            v.as_array()
                .cloned()
                .ok_or_else(|| format!("scene: `{key}` must be a list"))
        };
        let series = |points: &Value, key: &str| -> Result<Series, String> {
            let mut s = Series::default();
            let name = if key == "mm_h" { "rain" } else { "series" };
            for p in list(points, name)? {
                s.push(number(&p, "t_s")?, number(&p, key)?);
            }
            Ok(s)
        };
        run.rain = series(&v["rain"], "mm_h")?;
        for inflow in list(&v["inflows"], "inflows")? {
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
///
/// Beside the frames, so that someone else can count the water: `<out>.water.csv`
/// has one line per frame with what had entered, left through the edges and stayed
/// by then, in m3; a finished run also leaves `<out>.depth`, the last depths as
/// little-endian `f64` metres in the order of the frames.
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
    let beside = |suffix: &str| {
        let mut name = out.as_os_str().to_owned();
        name.push(suffix);
        name
    };
    fs::write(beside(".engine"), format!("{note}\n"))?;
    // That of an earlier run must not pass for this one's.
    match fs::remove_file(beside(".depth")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let mut water = fs::File::create(beside(".water.csv"))?;
    writeln!(
        water,
        "frame,t_s,rain_m3,inflow_m3,infiltrated_m3,outflow_m3,stored_m3"
    )?;
    let mut file = fs::File::create(out)?;
    for i in 0..=count {
        scene
            .run
            .advance_to(scene.duration_s * i as f64 / FRAMES as f64)?;
        let classes = classify(scene.run.solver.depth());
        file.write_all(&classes)?;
        let b = scene.run.solver.budget();
        writeln!(
            water,
            "{i},{},{},{},{},{},{}",
            scene.run.solver.time(),
            b.rain,
            b.inflow,
            b.infiltrated,
            b.outflow,
            b.stored
        )?;
        progress(i, &scene.run, &classes);
    }
    let depth = scene.run.solver.depth();
    let bytes: Vec<u8> = depth.iter().flat_map(|h| h.to_le_bytes()).collect();
    fs::write(beside(".depth"), bytes)?;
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

    #[test]
    fn missing_or_negative_water_in_a_scene_stops_it() {
        let dir = std::env::temp_dir().join(format!("cauce-run-bad-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("bed.u16"), [0u8; 4]).unwrap();
        let why = |rain: Value, inflows: Value| {
            let scene = json!({
                "grid": {"nx": 2, "ny": 1, "cell_m": 30},
                "terrain": {"file": "bed.u16", "offset_m": 0, "scale_m": 1},
                "manning": 0.03,
                "rain": rain,
                "inflows": inflows,
                "duration_s": 1440,
            });
            fs::write(dir.join("scene.json"), scene.to_string()).unwrap();
            match Scene::load(&dir, 1.0, None) {
                Err(e) => e.to_string(),
                Ok(mut s) => s.run.advance_to(60.0).unwrap_err().to_string(),
            }
        };
        let river = |series: Value| json!([{"col": 0, "row": 0, "series": series}]);
        assert_eq!(why(Value::Null, json!([])), "scene: `rain` must be a list");
        assert_eq!(
            why(json!([]), Value::Null),
            "scene: `inflows` must be a list"
        );
        assert_eq!(
            why(json!([]), river(Value::Null)),
            "scene: `series` must be a list"
        );
        assert_eq!(
            why(json!([{"t_s": 0, "mm_h": null}]), json!([])),
            "scene: `mm_h` must be a number"
        );
        assert_eq!(
            why(json!([{"t_s": 0, "mm_h": -9999}]), json!([])),
            "stopped: rain point 1: value -9999 is negative at hour 0"
        );
        assert_eq!(
            why(json!([]), river(json!([{"t_s": 0, "m3_s": -9999}]))),
            "stopped: inflow 1 point 1: value -9999 is negative at hour 0"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_finished_run_can_be_counted_from_its_files() {
        let dir = std::env::temp_dir().join(format!("cauce-run-count-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        // A slope of three 30 m cells, open at its low end.
        let scene = json!({
            "grid": {"nx": 3, "ny": 1, "cell_m": 30},
            "terrain": {"file": "bed.u16", "offset_m": 0, "scale_m": 1},
            "edges": {"north": "wall", "south": "wall", "west": "wall", "east": "open"},
            "manning": 0.03,
            "rain": [{"t_s": 0, "mm_h": 100}],
            "inflows": [],
            "duration_s": 1440,
        });
        fs::write(dir.join("scene.json"), scene.to_string()).unwrap();
        let bed: Vec<u8> = [6u16, 3, 0].iter().flat_map(|z| z.to_le_bytes()).collect();
        fs::write(dir.join("bed.u16"), bed).unwrap();
        let out = dir.join("out.raw");
        let mut scene = Scene::load(&dir, 1.0, None).unwrap();
        write_frames(&mut scene, &out, FRAMES, |_, _, _| {}).unwrap();

        let stored: f64 = fs::read(dir.join("out.raw.depth"))
            .unwrap()
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| f64::from_le_bytes(*b) * 900.0)
            .sum();
        let water = fs::read_to_string(dir.join("out.raw.water.csv")).unwrap();
        let lines: Vec<Vec<f64>> = water
            .lines()
            .skip(1)
            .map(|l| l.split(',').map(|v| v.parse().unwrap()).collect())
            .collect();
        assert_eq!(lines.len(), FRAMES + 1);
        for line in &lines {
            let [_, t, rain, inflow, infiltrated, outflow, stored] = line[..] else {
                panic!("{line:?}");
            };
            // The rain is counted here from the scene, not taken from the run.
            let fallen = 0.1 * t / 3600.0 * 3.0 * 900.0;
            assert!((rain - fallen).abs() <= 1e-6 * fallen, "{line:?}");
            assert!((rain + inflow - infiltrated - outflow - stored).abs() <= 1e-6 * fallen);
        }
        let last = &lines[FRAMES];
        assert!(last[5] > 0.1 * last[2], "{last:?}");
        assert!(
            (stored - last[6]).abs() <= 1e-6 * last[2],
            "{stored} {last:?}"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
