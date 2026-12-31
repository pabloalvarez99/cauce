//! Cases where an explicit step can take more water out of a cell than it holds.

use cauce_shallow::{Budget, Edges, Solver};

/// A thin layer at the top of a 3 m step (30 m cells), closed walls. The layer
/// starts at rest, so the step length taken from that state is far too long for
/// the speed it reaches inside the step. Found by cauce-sol: clipping the
/// negative depth created 30 m3 out of 90 in one step.
#[test]
fn a_thin_layer_over_a_bed_step_creates_no_water() {
    let mut s = Solver::new(3, 1, 30.0, &[3.0, 0.0, 0.0], Edges::default()).unwrap();
    s.set_depth(&[0.1, 0.0, 0.0]).unwrap();
    for _ in 0..50 {
        s.step(10.0);
        let b = s.budget();
        assert!(b.error().abs() < 1e-6, "{b:?}");
        assert!(s.depth().iter().all(|&h| h >= 0.0));
    }
}

/// The same over many heights of step and layer, in both directions.
#[test]
fn bed_steps_of_any_height_create_no_water() {
    for drop in [0.05, 0.5, 3.0, 30.0, 300.0] {
        for depth in [1e-4, 0.01, 0.1, 1.0, 10.0] {
            for (nx, ny) in [(3, 1), (1, 3), (3, 3)] {
                let mut bed = vec![0.0; nx * ny];
                bed[0] = drop;
                let mut water = vec![0.0; nx * ny];
                water[0] = depth;
                let mut s = Solver::new(nx, ny, 30.0, &bed, Edges::default()).unwrap();
                s.set_depth(&water).unwrap();
                s.advance(300.0);
                let b = s.budget();
                assert!(
                    b.error().abs() <= 1e-9 * b.initial + 1e-6,
                    "drop {drop} depth {depth} {nx}x{ny}: {b:?}"
                );
            }
        }
    }
}

/// Repeatable pseudo-random values in [0, 1).
fn noise(seed: u64) -> impl FnMut() -> f64 {
    let mut x = seed;
    move || {
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (x >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// Closed boxes: ground sloping 0 to 50 % (flat, along x, along y, diagonal, a
/// valley), smooth or rough, mostly dry, with water against walls and in corners,
/// in several cell sizes. The water stays within one part in a million.
#[test]
fn closed_boxes_keep_their_water() {
    let (nx, ny) = (19, 13);
    let mut redone = 0;
    for slope in [0.0, 0.01, 0.1, 0.3, 0.5] {
        for shape in 0..4 {
            for rough in [0.0, 1.0] {
                for (dx, manning) in [(1.0, 0.0), (10.0, 0.03), (30.0, 0.0), (90.0, 0.03)] {
                    for water in 0..4 {
                        let mut random = noise(1 + shape as u64 * 17 + water as u64);
                        let bed: Vec<f64> = (0..nx * ny)
                            .map(|k| {
                                let (i, j) = ((k % nx) as f64, (k / nx) as f64);
                                let run = match shape {
                                    0 => i,
                                    1 => j,
                                    2 => i + j,
                                    _ => (i - 9.0).abs() + j,
                                };
                                dx * (slope * run + rough * 0.3 * random())
                            })
                            .collect();
                        let depth: Vec<f64> = (0..nx * ny)
                            .map(|k| {
                                let (i, j) = (k % nx, k / nx);
                                let r = random();
                                match water {
                                    // A block in the high corner, one in the low corner.
                                    0 if i >= nx - 4 && j >= ny - 4 => 2.0,
                                    1 if i < 3 && j < 3 => 0.5,
                                    // Scattered puddles, and a film everywhere.
                                    2 if r < 0.1 => 10.0 * r,
                                    3 => 1e-3 * r,
                                    _ => 0.0,
                                }
                            })
                            .collect();
                        let mut s = Solver::new(nx, ny, dx, &bed, Edges::default()).unwrap();
                        s.set_manning(manning);
                        s.set_depth(&depth).unwrap();
                        for step in 0..300 {
                            s.step(10.0);
                            let b = s.budget();
                            assert!(
                                b.error().abs() <= 1e-6 * b.initial,
                                "slope {slope} shape {shape} rough {rough} dx {dx} water {water} step {step}: {b:?}"
                            );
                        }
                        assert!(s.depth().iter().all(|&h| h >= 0.0));
                        redone += s.rejected_steps();
                    }
                }
            }
        }
    }
    // The cases do reach the situation the test is about.
    assert!(redone > 0);
}

/// Taking a step again does not depend on the thread count or on skipping dry
/// blocks: the same bits, and the same steps redone.
#[test]
fn redone_steps_give_the_same_bits_however_they_are_computed() {
    let (nx, ny) = (64, 48);
    let mut random = noise(7);
    // Rough ground with a thin film on two patches: the film alone allows a long
    // step, far too long for the speed it reaches on the way down. Dry ground
    // between the patches gives the skipping something to do.
    let bed: Vec<f64> = (0..nx * ny).map(|_| 0.3 * random()).collect();
    let depth: Vec<f64> = (0..nx * ny)
        .map(|k| {
            let (i, j) = (k % nx, k / nx);
            let film = 1e-3 * random();
            if (i < 24 && j < 16) || (i > 48 && j > 32) {
                film
            } else {
                0.0
            }
        })
        .collect();
    let run = |threads: usize, skip: bool| {
        let mut s = Solver::new(nx, ny, 1.0, &bed, Edges::default()).unwrap();
        s.set_threads(threads).unwrap();
        s.set_skip_dry(skip);
        s.set_depth(&depth).unwrap();
        s.advance(20.0);
        assert!(s.budget().closes(), "{:?}", s.budget());
        let bits: Vec<u64> = s.depth().iter().map(|h| h.to_bits()).collect();
        (bits, s.rejected_steps())
    };
    let whole = run(1, false);
    assert!(whole.1 > 0);
    for (threads, skip) in [(1, true), (3, false), (3, true)] {
        assert!(
            run(threads, skip) == whole,
            "{threads} threads, skip {skip}"
        );
    }
}

/// Every run above asks its budget to close; this asks that it can say no.
#[test]
fn a_budget_that_lost_or_gained_water_does_not_close() {
    let sound = Budget {
        initial: 100.0,
        rain: 10.0,
        inflow: 5.0,
        infiltrated: 3.0,
        outflow: 2.0,
        stored: 110.0,
    };
    assert!(sound.closes());
    for off in [-0.001, 0.001] {
        let budget = Budget {
            stored: sound.stored + off,
            ..sound
        };
        assert!(!budget.closes(), "{budget:?}");
    }
}
