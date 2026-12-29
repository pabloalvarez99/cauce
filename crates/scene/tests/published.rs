//! The committed scene must stay consistent with what the contract promises.

use std::fs;
use std::path::PathBuf;

fn file(name: &str) -> Vec<u8> {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/events/atacama-2015-chanaral");
    fs::read(dir.join(name)).unwrap()
}

#[test]
fn grids_agree_with_each_other() {
    let cells = 500 * 300;
    assert!(cells <= 150_000);
    let (terrain, bed, observed) = (file("terrain.u16"), file("bed.f32"), file("observed.u8"));
    assert_eq!(
        (terrain.len(), bed.len(), observed.len()),
        (2 * cells, 4 * cells, cells)
    );
    let json = String::from_utf8(file("scene.json")).unwrap();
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
}
