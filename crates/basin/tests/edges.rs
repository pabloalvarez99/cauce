//! Flat ground, no rain, the end of the record and storms cut into pieces.

use cauce_basin::route::Hydrograph;
use cauce_basin::{GreenAmpt, Grid, Texture, closed_basins, drain};

#[test]
fn flat_ground_drains_every_cell_once_and_holds_no_lake() {
    let flat = Grid::filled(7, 5, 12.0);
    let d = drain(&flat, &[false; 35]);
    let mut order = d.order.clone();
    order.sort_unstable();
    assert_eq!(order, (0..35).collect::<Vec<u32>>());
    let total = d.accumulate(&[1.0; 35]);
    let leaving: f64 = (0..35)
        .filter(|&k| d.down[k].is_none())
        .map(|k| total[k])
        .sum();
    assert_eq!(leaving, 35.0);
    assert!((0..35).all(|k| d.down[k].is_some() != flat.on_edge(k)));
    assert!(closed_basins(&flat, &d, 0.0, 1).is_empty());
}

#[test]
fn water_still_on_the_way_when_the_record_ends_is_not_piled_on_the_last_step() {
    let mut h = Hydrograph::new(100.0, 4);
    h.add(0.0, 350.0, 500.0);
    h.add(0.0, 400.0, 500.0);
    h.add(0.0, 1.0e9, 500.0);
    assert_eq!(h.volume, [0.0, 0.0, 0.0, 250.0]);
}

#[test]
fn no_rain_soaks_nothing_and_a_dry_spell_keeps_what_soaked_in() {
    let soil = Texture::Loam.soil();
    let mut g = GreenAmpt::new(soil, 0.2);
    assert_eq!([g.step(0.0, 3600.0), g.step(1.0e-5, 0.0)], [0.0, 0.0]);
    let wet = g.step(40.0e-3 / 3600.0, 3600.0);
    assert!(wet > 0.0);
    assert_eq!([g.step(0.0, 3600.0), g.step(-1.0, 3600.0)], [0.0, 0.0]);
    assert_eq!(g.infiltrated(), wet);
}

#[test]
fn saturated_soil_takes_only_its_conductivity() {
    let soil = Texture::Clay.soil();
    for saturation in [1.0, 7.0] {
        let mut g = GreenAmpt::new(soil, saturation);
        let got = g.step(50.0e-3 / 3600.0, 7200.0);
        let want = soil.conductivity * 7200.0;
        assert!((got - want).abs() < 1e-12, "{got} {want}");
    }
    // And under 0 is bone dry, no drier.
    let rate = 50.0e-3 / 3600.0;
    assert_eq!(
        GreenAmpt::new(soil, -3.0).step(rate, 7200.0),
        GreenAmpt::new(soil, 0.0).step(rate, 7200.0)
    );
}
