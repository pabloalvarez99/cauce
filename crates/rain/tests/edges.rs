//! The ends of a series, the ends of the snow band and points off the lattice.

use cauce_rain::{Lattice, Series, liquid_fraction};

#[test]
fn a_series_takes_each_point_at_its_own_time() {
    let s = Series::new(vec![(0.0, 2.0), (10.0, 8.0), (20.0, 0.0), (30.0, 0.0)]);
    assert_eq!(
        [s.at(0.0), s.at(10.0), s.at(15.0), s.at(20.0), s.at(25.0)],
        [2.0, 8.0, 4.0, 0.0, 0.0]
    );
}

#[test]
#[should_panic(expected = "times must increase")]
fn a_repeated_time_is_refused() {
    Series::new(vec![(0.0, 1.0), (0.0, 2.0)]);
}

#[test]
#[should_panic(expected = "empty series")]
fn an_empty_series_is_refused_rather_than_read_as_no_rain() {
    Series::new(Vec::new());
}

#[test]
fn the_snow_band_is_300_m_and_the_fraction_stays_between_0_and_1() {
    // Freezing level 4300 m: snow line 4000 m, band 3850 to 4150 m.
    assert_eq!(
        [3700.0, 3850.0, 3925.0, 4150.0, 4500.0].map(|z| liquid_fraction(z, 4300.0)),
        [1.0, 1.0, 0.75, 0.0, 0.0]
    );
}

#[test]
fn a_point_off_the_lattice_takes_the_edge_and_weights_still_add_to_one() {
    let lattice = |rows, cols| Lattice {
        south: -28.0,
        west: -71.0,
        step: 0.25,
        rows,
        cols,
    };
    for (rows, cols) in [(3, 4), (1, 4), (3, 1), (1, 1)] {
        let l = lattice(rows, cols);
        for (lon, lat, row, col) in [
            (-99.0, -99.0, 0, 0),
            (99.0, -99.0, 0, cols - 1),
            (-99.0, 99.0, rows - 1, 0),
            (99.0, 99.0, rows - 1, cols - 1),
        ] {
            let w = l.weights(lon, lat);
            assert!(w.iter().all(|&(p, w)| p < rows * cols && w >= 0.0));
            assert!((w.iter().map(|w| w.1).sum::<f64>() - 1.0).abs() < 1e-12);
            let corner: f64 = w
                .iter()
                .filter(|w| w.0 == row * cols + col)
                .map(|w| w.1)
                .sum();
            assert!((corner - 1.0).abs() < 1e-12, "{rows}x{cols} {w:?}");
        }
    }
}
