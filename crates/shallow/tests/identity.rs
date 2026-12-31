//! Leaving dry blocks out, and using threads, must not change a single bit.

use cauce_shallow::{Edge, Edges, Params, Solver};

const NX: usize = 101;
const NY: usize = 67;

fn bed() -> Vec<f64> {
    (0..NX * NY)
        .map(|k| {
            let (x, y) = ((k % NX) as f64, (k / NX) as f64);
            // A valley falling to the south and west, with rough sides.
            0.3 * (x - 60.0).abs()
                + 0.4 * (NY as f64 - y)
                + 0.05 * x
                + ((k * 7919) % 13) as f64 / 9.0
        })
        .collect()
}

/// Water from a lake, a point inflow and a spell of rain, over ground that starts
/// dry, so that blocks wake as it arrives. Returns the bits of everything kept.
fn run(dry: f64, edge: Edge, skip: bool, threads: usize) -> (Vec<u64>, f64) {
    let edges = Edges {
        north: edge,
        south: edge,
        west: edge,
        east: edge,
    };
    let mut solver = Solver::new(NX, NY, 10.0, &bed(), edges).unwrap();
    solver.set_params(Params {
        dry,
        ..Params::default()
    });
    solver.set_manning(0.035);
    solver.set_skip_dry(skip);
    solver.set_threads(threads).unwrap();
    let lake: Vec<f64> = (0..NX * NY)
        .map(|k| if k % NX < 7 && k / NX < 6 { 3.0 } else { 0.0 })
        .collect();
    solver.set_depth(&lake).unwrap();
    let mut least = 1.0_f64;
    for step in 0..900 {
        let dt = solver.step(5.0);
        least = least.min(solver.active_share());
        solver.add_volume(5 * NX + 90, 40.0 * dt).unwrap();
        if (300..360).contains(&step) {
            solver.add_rain(2e-5 * dt).unwrap();
        }
    }
    let mut bits = vec![
        solver.steps(),
        solver.time().to_bits(),
        solver.outflow().to_bits(),
    ];
    for cell in 0..NX * NY {
        let (east, north) = solver.velocity(cell);
        bits.extend([solver.depth()[cell], east, north].map(f64::to_bits));
        bits.push(solver.max_depth()[cell].to_bits());
        bits.push(solver.arrival_time()[cell].to_bits());
    }
    assert!(
        solver.budget().error().abs() < 1e-6,
        "{}",
        solver.budget().error()
    );
    (bits, least)
}

#[test]
fn skipping_dry_blocks_and_threads_change_no_bit() {
    for dry in [1e-6, 1e-3] {
        for edge in [Edge::Wall, Edge::Open] {
            let (full, all) = run(dry, edge, false, 1);
            assert_eq!(all, 1.0);
            for threads in [1, 3, 8] {
                let (bits, least) = run(dry, edge, true, threads);
                // Otherwise nothing was skipped and the comparison proves nothing.
                assert!(least < 0.5, "{least}");
                let differ = full.iter().zip(&bits).filter(|(a, b)| a != b).count();
                assert_eq!(differ, 0, "dry {dry} {edge:?} threads {threads}");
            }
        }
    }
}
