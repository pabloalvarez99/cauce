//! The committed scene must stay consistent with what the contract promises.

use std::fs;
use std::path::PathBuf;

const EVENTS: [&str; 2] = ["atacama-2015-chanaral", "licanten-2023"];

fn file(event: &str, name: &str) -> Vec<u8> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/events")
        .join(event);
    fs::read(dir.join(name)).unwrap()
}

#[test]
fn grids_agree_with_each_other() {
    EVENTS.into_iter().for_each(check_grids);
}

fn check_grids(event: &str) {
    let cells = 500 * 300;
    assert!(cells <= 150_000);
    let (terrain, bed, observed) = (
        file(event, "terrain.u16"),
        file(event, "bed.f32"),
        file(event, "observed.u8"),
    );
    assert_eq!(
        (terrain.len(), bed.len(), observed.len()),
        (2 * cells, 4 * cells, cells)
    );
    let json = String::from_utf8(file(event, "scene.json")).unwrap();
    let offset: f64 = json
        .split("\"offset_m\": ")
        .nth(1)
        .and_then(|s| s.split(',').next())
        .unwrap()
        .parse()
        .unwrap();
    for (t, b) in terrain
        .as_chunks::<2>()
        .0
        .iter()
        .zip(bed.as_chunks::<4>().0)
    {
        let height = offset + f64::from(u16::from_le_bytes(*t)) * 0.1;
        assert!((height - f64::from(f32::from_le_bytes(*b))).abs() < 1e-3);
    }
    assert!(observed.iter().all(|&v| v == 0 || v == 1 || v == 255));
    assert_eq!(file(event, "height.u16").len(), 2 * cells);
}

/// Total inflow of a scene at its highest, m3/s.
fn peak_inflow(json: &str) -> f64 {
    let mut total: Vec<f64> = Vec::new();
    for series in json.split("\"series\":[").skip(1) {
        let series = series.split(']').next().unwrap();
        for (i, point) in series.split("\"m3_s\":").skip(1).enumerate() {
            let q: f64 = point.split('}').next().unwrap().parse().unwrap();
            if i == total.len() {
                total.push(0.0);
            }
            total[i] += q;
        }
    }
    total.into_iter().fold(0.0, f64::max)
}

/// The untuned Licantén test must keep saying how far short it falls.
#[test]
fn licanten_peaks_are_what_the_texts_say() {
    let read = |name| String::from_utf8(file("licanten-2023", name)).unwrap();
    let (untuned, gauged) = (read("scene.json"), read("scene-gauged.json"));
    let (short, recorded) = (peak_inflow(&untuned), peak_inflow(&gauged));
    assert!((recorded - 5300.0).abs() < 1.0, "{recorded}");
    assert!(untuned.contains(&format!("{short:.0} m3/s")), "{short}");
    assert!(short < 0.25 * recorded);
    // Only the river is scaled: the rain on the terrain is the untuned one.
    let rain = |j: &str| {
        j.split("\"inflows\"")
            .next()
            .unwrap()
            .split("\"rain\"")
            .nth(1)
            .unwrap()
            .to_owned()
    };
    assert_eq!(rain(&untuned), rain(&gauged));
}
