//! One run of the solver, once, for `scripts/speed.py` to count its instructions.
//! `speed <name> 1` runs it; `speed <name> 0` only prepares its inputs.

use cauce_bindings::{Run, Series};
use cauce_shallow::{Edge, Edges};
use std::hint::black_box;

const WALLS: Edges = Edges {
    north: Edge::Wall,
    south: Edge::Wall,
    west: Edge::Wall,
    east: Edge::Wall,
};

/// What the phone computes: the page's dam break, 2 m against a dry bed in 200 cells,
/// drawn in 121 pictures until the front is near the end of the 100 m channel.
fn dam_break() -> (Run, f64, u32) {
    let (cells, length, behind) = (200usize, 100.0, 2.0_f64);
    let mut run = Run::new(cells, 1, length / 200.0, &[0.0; 200], WALLS, 0.0).expect("grid");
    let still: Vec<f64> = (0..cells)
        .map(|i| if i < cells / 2 { behind } else { 0.0 })
        .collect();
    run.solver.set_depth(&still).expect("water");
    let duration = 0.9 * length / 2.0 / (2.0 * (9.80665 * behind).sqrt());
    (run, duration, 120)
}

/// The same engine as for the published events, in two dimensions: ten minutes of rain
/// and a river on a 100 x 80 valley open downhill.
fn hillside() -> (Run, f64, u32) {
    let (nx, ny) = (100usize, 80usize);
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| 0.4 * (ny - k / nx) as f64 + 0.3 * ((k % nx) as f64 - 50.0).abs())
        .collect();
    let edges = Edges {
        south: Edge::Open,
        ..WALLS
    };
    let mut run = Run::new(nx, ny, 10.0, &bed, edges, 0.04).expect("grid");
    run.rain.push(0.0, 50.0);
    let mut river = Series::default();
    river.push(0.0, 20.0);
    run.inflows.push((nx * 2 + 50, river));
    (run, 600.0, 10)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().expect("function name");
    let go = args.next().as_deref() == Some("1");
    let (mut run, duration, pictures) = black_box(match name.as_str() {
        "dam_break" => dam_break(),
        "hillside" => hillside(),
        other => panic!("no function {other}"),
    });
    if go {
        for i in 1..=pictures {
            run.advance_to(duration * f64::from(i) / f64::from(pictures))
                .expect("the water adds up");
            black_box(run.solver.depth());
        }
    }
}
