//! Size against time and memory: `cargo run --release -p cauce-shallow --example scale`.
//!
//! `wet` rains on every cell; `valley` sends one inflow down a dry catchment.

use cauce_shallow::{Edge, Edges, Solver};
use std::time::Instant;

fn main() {
    println!("case    cells      steps  seconds  Mcell-steps/s");
    for case in ["wet", "valley"] {
        for n in [128, 256, 512, 1024] {
            run(case, n);
        }
    }
    let peak = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM"))
                .map(str::to_owned)
        });
    println!("peak {}", peak.unwrap_or_default());
}

fn run(case: &str, n: usize) {
    // A V-shaped valley falling south, 30 m cells.
    let bed: Vec<f64> = (0..n * n)
        .map(|k| {
            let (i, j) = ((k % n) as f64, (k / n) as f64);
            30.0 * (0.05 * (n as f64 - j) + 0.2 * (i - n as f64 / 2.0).abs())
        })
        .collect();
    let edges = Edges {
        south: Edge::Open,
        ..Edges::default()
    };
    let mut s = Solver::new(n, n, 30.0, &bed, edges).unwrap();
    s.set_manning(0.04);
    if case == "wet" {
        s.add_rain(0.02).unwrap();
        s.advance(60.0);
    }
    let start = Instant::now();
    let first = s.steps();
    let count = (20_000_000 / (n * n)).max(20);
    for _ in 0..count {
        if case == "valley" {
            s.add_volume(2 * n + n / 2, 2000.0).unwrap();
        }
        s.step(5.0);
    }
    let seconds = start.elapsed().as_secs_f64();
    let steps = s.steps() - first;
    println!(
        "{case:<7} {:<10} {steps:<6} {seconds:<8.2} {:.1}",
        n * n,
        (n * n) as f64 * steps as f64 / seconds / 1e6
    );
}
