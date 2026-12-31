//! No water, a box with no way out, a run cut short and scenes that are broken.

#![cfg(not(target_arch = "wasm32"))]

use cauce_run::{FRAMES, Scene, write_frames};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

/// Five by four flat cells of 10 m inside walls.
fn flat() -> Value {
    json!({
        "grid": {"nx": 5, "ny": 4, "cell_m": 10},
        "terrain": {"file": "bed.u16", "offset_m": 0, "scale_m": 1},
        "edges": {"north": "wall", "south": "wall", "west": "wall", "east": "wall"},
        "manning": 0.03,
        "rain": [],
        "inflows": [],
        "duration_s": 1440,
    })
}

fn write(name: &str, scene: &Value) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cauce-run-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("scene.json"), scene.to_string()).unwrap();
    fs::write(dir.join("bed.u16"), [0u8; 40]).unwrap();
    dir
}

/// The numbers of the last line of the water count.
fn last_count(out: &std::path::Path) -> Vec<f64> {
    let text = fs::read_to_string(out.with_extension("raw.water.csv")).unwrap();
    let line = text.lines().last().unwrap();
    line.split(',').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn no_rain_and_no_river_leave_the_ground_dry() {
    let dir = write("dry", &flat());
    let out = dir.join("out.raw");
    let mut scene = Scene::load(&dir, 1.0, None).unwrap();
    write_frames(&mut scene, &out, FRAMES, |_, _, _| {}).unwrap();
    let frames = fs::read(&out).unwrap();
    assert_eq!(frames.len(), (FRAMES + 1) * 20);
    assert!(frames.iter().all(|&c| c == 0));
    assert_eq!(last_count(&out)[2..], [0.0; 5]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn walls_keep_the_rain_and_the_river_scaled_by_the_factor() {
    let mut v = flat();
    // 36 mm/h for 720 s on 2000 m2 is 14.4 m3; 0.5 m3/s for 1440 s is 720 m3.
    v["rain"] = json!([{"t_s": 0, "mm_h": 36}, {"t_s": 720, "mm_h": 0}]);
    v["inflows"] = json!([{"col": 2, "row": 1, "series": [{"t_s": 0, "m3_s": 0.5}]}]);
    let dir = write("box", &v);
    let out = dir.join("out.raw");
    let mut scene = Scene::load(&dir, 2.0, None).unwrap();
    write_frames(&mut scene, &out, FRAMES, |_, _, _| {}).unwrap();
    let line = last_count(&out);
    let [_, t, rain, inflow, infiltrated, outflow, stored] = line[..] else {
        panic!("{line:?}");
    };
    assert!((t - 1440.0).abs() < 1e-3, "{t}");
    assert!((rain - 28.8).abs() < 1e-6, "{rain}");
    assert!((inflow - 1440.0).abs() < 1e-6, "{inflow}");
    assert_eq!([infiltrated, outflow], [0.0, 0.0]);
    assert!((stored - 1468.8).abs() < 1e-6, "{stored}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_run_cut_short_leaves_whole_frames_and_no_final_depths() {
    let dir = write("cut", &flat());
    let out = dir.join("out.raw");
    // The depths of an earlier, finished run.
    fs::write(dir.join("out.raw.depth"), b"old").unwrap();
    let mut scene = Scene::load(&dir, 1.0, None).unwrap();
    let cut = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        write_frames(&mut scene, &out, FRAMES, |i, _, _| assert!(i < 9, "cut"))
    }));
    assert!(cut.is_err());
    assert_eq!(fs::read(&out).unwrap().len(), 10 * 20);
    assert!((last_count(&out)[1] - 90.0).abs() < 1e-3);
    assert!(!dir.join("out.raw.depth").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_broken_scene_is_refused_rather_than_run_with_less_water() {
    let why = |name: &str, scene: &Value| {
        let dir = write(name, scene);
        let loaded = Scene::load(&dir, 1.0, None);
        fs::remove_dir_all(dir).unwrap();
        loaded
            .err()
            .unwrap_or_else(|| panic!("{name} was accepted"))
            .to_string()
    };
    let mut v = flat();
    v["rain"] = json!([{"t_s": 0}]);
    assert!(why("no-mm", &v).contains("mm_h"));
    let mut v = flat();
    v["inflows"] = json!([{"col": 5, "row": 0, "series": []}]);
    assert!(why("outside", &v).contains("outside the grid"));
    let mut v = flat();
    v["grid"]["ny"] = json!(5);
    assert!(why("short", &v).contains("wrong length"));
}
