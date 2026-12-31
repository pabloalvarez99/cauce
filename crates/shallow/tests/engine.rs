//! Ties `ENGINE` to the bits of a reference case: results cannot change in silence.

use cauce_shallow::{ENGINE, Edge, Edges, Solver};

#[test]
fn a_change_of_results_needs_a_new_engine_number() {
    let (nx, ny) = (40, 24);
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| 1.5 * (ny - k / nx) as f64 + ((k % nx) as f64 - 17.0).abs() + (k % 7) as f64 / 3.0)
        .collect();
    let edges = Edges {
        south: Edge::Open,
        ..Edges::default()
    };
    let mut solver = Solver::new(nx, ny, 10.0, &bed, edges).unwrap();
    solver.set_manning(0.04);
    for _ in 0..600 {
        let dt = solver.step(2.0);
        solver.add_rain(3e-5 * dt).unwrap();
        solver.add_volume(nx + 5, 3.0 * dt).unwrap();
    }
    let hash = solver
        .depth()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, d| {
            (h ^ d.to_bits()).wrapping_mul(0x0100_0000_01b3)
        });
    assert_eq!(
        (ENGINE, hash),
        (3, 0x3c8f95c447fb4f6b),
        "raise ENGINE, then record the new bits"
    );
}
