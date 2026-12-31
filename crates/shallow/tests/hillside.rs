//! Rain on a real steep hillside has to reach the bottom when it should.
//!
//! Until `fix(shallow): no second-order slopes where the ground steps more than the
//! depth`, the sheet of water stayed on the slope: the ground drops about 10 m from
//! cell to cell and the water is a centimetre deep.
//!
//! The profile follows the steepest descent from a ridge south of Chañaral, sampled
//! every 30 m from Copernicus DEM GLO-30 © DLR e.V. 2010-2014 and © Airbus Defence
//! and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA.

use cauce_shallow::{Edge, Edges, Solver};

#[rustfmt::skip]
const BED: [f64; 48] = [
    628.3, 611.0, 593.3, 574.7, 557.4, 540.9, 524.6, 510.2, 497.9, 486.6, 475.5, 463.4,
    448.8, 432.1, 414.2, 400.0, 386.9, 376.1, 367.3, 360.7, 352.0, 340.4, 329.1, 318.6,
    308.4, 300.6, 292.8, 284.7, 276.0, 269.9, 262.7, 252.2, 244.9, 238.8, 232.0, 224.4,
    220.5, 214.8, 211.5, 204.7, 201.4, 199.0, 194.1, 187.6, 181.4, 174.7, 168.2, 162.2,
];
const DX: f64 = 30.0;
const MANNING: f64 = 0.04;
/// 20 mm in one hour, in m/s.
const RAIN: f64 = 0.02 / 3600.0;

#[test]
fn an_hour_of_rain_runs_off_a_steep_hillside() {
    let n = BED.len();
    let edges = Edges {
        east: Edge::Open,
        ..Edges::default()
    };
    let mut solver = Solver::new(n, 1, DX, &BED, edges).unwrap();
    solver.set_manning(MANNING);

    // The kinematic wave: time to concentrate on the mean slope.
    let length = n as f64 * DX;
    let slope = (BED[0] - BED[n - 1]) / (length - DX);
    let concentration = (MANNING * length / (slope.sqrt() * RAIN.powf(2.0 / 3.0))).powf(0.6);
    assert!((1200.0..2400.0).contains(&concentration), "{concentration}");

    let until = |t: f64, solver: &mut Solver| {
        while solver.time() < t {
            let dt = solver.step((t - solver.time()).min(5.0));
            if solver.time() <= 3600.0 {
                solver.add_rain(RAIN * dt).unwrap();
            }
        }
    };
    // Well after concentration the slope sheds what it receives.
    until(3000.0, &mut solver);
    let before = solver.outflow();
    until(3600.0, &mut solver);
    let shed = (solver.outflow() - before) / (RAIN * 600.0 * length * DX);
    assert!((0.9..1.05).contains(&shed), "sheds {shed} of the rain rate");

    // An hour after the rain ends, what the kinematic recession leaves behind. With
    // q = a h^(5/3), the depth `h` found at the outlet solves
    // a h^(5/3) / i + 5/3 a h^(2/3) t = length, and the water above it is
    // a (5/8 h^(8/3) / i + 2/3 t h^(5/3)) per metre of width.
    until(7200.0, &mut solver);
    let (a, t) = (slope.sqrt() / MANNING, 3600.0);
    let mut h = 0.01_f64;
    for _ in 0..50 {
        h = ((length - a * h.powf(5.0 / 3.0) / RAIN) / (5.0 / 3.0 * a * t)).powf(1.5);
    }
    let left = a * (0.625 * h.powf(8.0 / 3.0) / RAIN + 2.0 / 3.0 * t * h.powf(5.0 / 3.0));
    let expected = 1.0 - left / (RAIN * 3600.0 * length);
    let arrived = solver.outflow() / solver.budget().rain;
    assert!(
        (arrived - expected).abs() < 0.02,
        "{arrived} of the rain reached the bottom, expected {expected}"
    );
}
