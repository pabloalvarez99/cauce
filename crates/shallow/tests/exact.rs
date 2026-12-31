//! The solver against solutions known on paper.

use cauce_shallow::{Edge, Edges, Error, Solver};

const G: f64 = 9.806_65;

/// A channel along x, one cell wide, walls all round.
fn channel(n: usize, dx: f64, bed: impl Fn(f64) -> f64) -> Solver {
    let z: Vec<f64> = (0..n).map(|i| bed((i as f64 + 0.5) * dx)).collect();
    Solver::new(n, 1, dx, &z, Edges::default()).unwrap()
}

#[test]
fn lake_at_rest_stays_at_rest() {
    let (nx, ny) = (60, 40);
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| {
            let (x, y) = ((k % nx) as f64, (k / nx) as f64);
            // Rough ground with islands above the waterline.
            1.5 * (0.31 * x).sin() * (0.23 * y).cos() + 0.7 * ((x * 7.0 + y * 13.0) % 5.0) / 5.0
        })
        .collect();
    let level = 0.4;
    let h: Vec<f64> = bed.iter().map(|z| (level - z).max(0.0)).collect();
    let mut s = Solver::new(nx, ny, 10.0, &bed, Edges::default()).unwrap();
    s.set_depth(&h).unwrap();
    s.advance(600.0);
    for (k, (&now, &was)) in s.depth().iter().zip(&h).enumerate() {
        assert!(
            (now - was).abs() < 1e-12,
            "depth moved in cell {k}: {}",
            now - was
        );
        let (u, v) = s.velocity(k);
        assert!(
            u.abs() < 1e-10 && v.abs() < 1e-10,
            "cell {k} moves: {u} {v}"
        );
    }
}

/// Relative L1 error in depth of a dam break with still water on both sides.
fn dam_break(n: usize, hl: f64, hr: f64, exact: impl Fn(f64) -> f64, t: f64) -> f64 {
    let dx = 100.0 / n as f64;
    let mut s = channel(n, dx, |_| 0.0);
    let h: Vec<f64> = (0..n)
        .map(|i| if (i as f64 + 0.5) * dx < 50.0 { hl } else { hr })
        .collect();
    s.set_depth(&h).unwrap();
    s.advance(t);
    let (mut err, mut norm) = (0.0, 0.0);
    for (i, &d) in s.depth().iter().enumerate() {
        let e = exact(((i as f64 + 0.5) * dx - 50.0) / t);
        err += (d - e).abs();
        norm += e;
    }
    err / norm
}

/// Ritter (1892): dam break onto a dry bed, as a function of x/t.
fn ritter(hl: f64) -> impl Fn(f64) -> f64 {
    let c = (G * hl).sqrt();
    move |xi| {
        if xi <= -c {
            hl
        } else if xi >= 2.0 * c {
            0.0
        } else {
            (2.0 * c - xi).powi(2) / (9.0 * G)
        }
    }
}

/// Stoker (1957): dam break onto still water, with a shock.
fn stoker(hl: f64, hr: f64) -> impl Fn(f64) -> f64 {
    let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
    // Depth between the rarefaction and the shock, by bisection on the velocity jump.
    let (mut lo, mut hi) = (hr, hl);
    for _ in 0..100 {
        let h = 0.5 * (lo + hi);
        let rarefaction = 2.0 * (cl - (G * h).sqrt());
        let shock = (h - hr) * (0.5 * G * (h + hr) / (h * hr)).sqrt();
        if rarefaction > shock { lo = h } else { hi = h }
    }
    let hm = lo;
    let um = 2.0 * (cl - (G * hm).sqrt());
    let shock = hm * um / (hm - hr);
    assert!(shock > cr);
    move |xi| {
        if xi <= -cl {
            hl
        } else if xi <= um - (G * hm).sqrt() {
            (2.0 * cl - xi).powi(2) / (9.0 * G)
        } else if xi <= shock {
            hm
        } else {
            hr
        }
    }
}

#[test]
fn ritter_dry_dam_break_converges() {
    let e = [100, 200, 400, 800].map(|n| dam_break(n, 2.0, 0.0, ritter(2.0), 4.0));
    println!("ritter L1 {e:?}");
    assert!(e[2] < 0.01, "{e:?}");
    assert!(e.windows(2).all(|w| w[1] < 0.65 * w[0]), "{e:?}");
}

#[test]
fn stoker_wet_dam_break_converges() {
    let e = [100, 200, 400, 800].map(|n| dam_break(n, 2.0, 0.5, stoker(2.0, 0.5), 4.0));
    println!("stoker L1 {e:?}");
    assert!(e[2] < 0.005, "{e:?}");
    assert!(e.windows(2).all(|w| w[1] < 0.65 * w[0]), "{e:?}");
}

/// Thacker (1981): a flat water surface swinging in a paraboloid, moving shoreline included.
fn thacker(n: usize) -> (f64, f64) {
    let (side, a, h0, amp) = (4.0, 1.0, 0.1, 0.5);
    let dx = side / n as f64;
    let omega = (2.0 * G * h0).sqrt() / a;
    let pos = |k: usize| {
        let x = ((k % n) as f64 + 0.5) * dx - side / 2.0;
        // Row 0 is north.
        let y = side / 2.0 - ((k / n) as f64 + 0.5) * dx;
        (x, y)
    };
    let bed: Vec<f64> = (0..n * n)
        .map(|k| {
            let (x, y) = pos(k);
            h0 * (x * x + y * y) / (a * a)
        })
        .collect();
    let depth = |k: usize, t: f64| {
        let (x, y) = pos(k);
        let surface =
            amp * h0 / (a * a) * (2.0 * x * (omega * t).cos() + 2.0 * y * (omega * t).sin() - amp);
        (surface + h0 - bed[k]).max(0.0)
    };
    let h: Vec<f64> = (0..n * n).map(|k| depth(k, 0.0)).collect();
    let mut s = Solver::new(n, n, dx, &bed, Edges::default()).unwrap();
    s.set_depth(&h).unwrap();
    for (k, &d) in h.iter().enumerate() {
        if d > 0.0 {
            s.set_velocity(k, 0.0, amp * omega);
        }
    }
    let period = 2.0 * std::f64::consts::PI / omega;
    s.advance(period);
    let (mut err, mut norm) = (0.0, 0.0);
    for (k, &d) in s.depth().iter().enumerate() {
        err += (d - depth(k, period)).abs();
        norm += depth(k, period);
    }
    (err / norm, s.budget().error().abs() / s.budget().initial)
}

#[test]
fn thacker_swinging_surface_converges() {
    let e = [50, 100, 200].map(thacker);
    println!("thacker (L1, mass) {e:?}");
    assert!(e[2].0 < 0.02, "{e:?}");
    assert!(e[1].0 < 0.6 * e[0].0 && e[2].0 < 0.6 * e[1].0, "{e:?}");
    assert!(e.iter().all(|r| r.1 < 1e-12), "{e:?}");
}

fn check_amount(add: impl Fn(&mut Solver, f64) -> Result<(), Error>) {
    let mut s = channel(2, 10.0, |_| 0.0);
    s.set_depth(&[0.5, 0.0]).unwrap();
    s.step(0.1);
    let depth = s.depth().to_vec();
    let budget = s.budget();
    let time = s.time();
    for amount in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(add(&mut s, amount), Err(Error::Field), "{amount}");
        assert_eq!(s.depth(), depth);
        assert_eq!(s.budget(), budget);
        assert_eq!(s.time(), time);
    }
    // Water cannot be added in negative amounts: refused, not rounded up to none.
    for amount in [-9999.0, -f64::MIN_POSITIVE] {
        assert_eq!(add(&mut s, amount), Err(Error::Field), "{amount}");
        assert_eq!(s.depth(), depth);
        assert_eq!(s.budget(), budget);
    }
    add(&mut s, -0.0).unwrap();
    assert_eq!(s.depth(), depth);
    assert_eq!(s.budget(), budget);
}

#[test]
fn rain_must_be_finite() {
    check_amount(Solver::add_rain);
}

#[test]
fn inflow_must_be_finite() {
    check_amount(|s, amount| s.add_volume(1, amount));
}

#[test]
fn a_rain_field_must_be_finite_and_not_negative() {
    // The good cell comes first: nothing of a refused field may fall.
    check_amount(|s, amount| s.add_rain_field(&[0.0, amount]));
    let mut s = channel(2, 10.0, |_| 0.0);
    assert_eq!(s.add_rain_field(&[0.01, -9999.0]), Err(Error::Field));
    assert_eq!(s.volume(), 0.0);
}

#[test]
fn a_refused_amount_says_that_water_cannot_be_negative() {
    let why = Error::Field.to_string();
    assert!(why.contains("cannot be negative"), "{why}");
}

/// Steady rain on a tilted plane: discharge grows linearly downslope and friction
/// balances gravity, h = (n q / sqrt(S))^(3/5). The sheet is far thinner than the
/// drop between cells, which is where a plain hydrostatic reconstruction fails.
#[test]
fn rain_on_a_steep_plane_reaches_the_kinematic_depth() {
    let (n, dx, slope, manning) = (100, 30.0, 0.2, 0.05);
    let rain = 20.0 / 1000.0 / 3600.0;
    let z: Vec<f64> = (0..n).map(|i| slope * dx * (n - i) as f64).collect();
    let mut s = Solver::new(
        n,
        1,
        dx,
        &z,
        Edges {
            east: Edge::Open,
            ..Edges::default()
        },
    )
    .unwrap();
    s.set_manning(manning);
    for _ in 0..7200 {
        s.add_rain(rain * 1.0).unwrap();
        s.advance(1.0);
    }
    for i in [25, 50, 75, 90] {
        let q = rain * (i as f64 + 0.5) * dx;
        let want = (manning * q / f64::sqrt(slope)).powf(0.6);
        let got = s.depth()[i];
        println!(
            "cell {i}: depth {got:.5} want {want:.5} (drop per cell {})",
            slope * dx
        );
        assert!((got / want - 1.0).abs() < 0.05, "cell {i}: {got} vs {want}");
    }
    let b = s.budget();
    assert!(b.error().abs() < 1e-9 * b.rain, "{b:?}");
}

#[test]
fn closed_box_conserves_mass_and_the_budget_closes_with_open_edges() {
    let (nx, ny) = (50, 50);
    let bed: Vec<f64> = (0..nx * ny)
        .map(|k| 0.8 * (k % nx) as f64 + 3.0 * ((k / nx) as f64 * 0.4).sin().abs())
        .collect();
    for edge in [Edge::Wall, Edge::Open] {
        let edges = Edges {
            north: edge,
            south: edge,
            west: edge,
            east: edge,
        };
        let mut s = Solver::new(nx, ny, 30.0, &bed, edges).unwrap();
        s.set_manning(0.04);
        for minute in 0..60 {
            s.add_rain(if minute < 30 { 0.001 } else { 0.0 }).unwrap();
            s.add_volume(10 * nx + 25, 500.0).unwrap();
            s.take_depth(20 * nx + 3, 0.01);
            // Before the water moves: with far more of it than was put in, the steps get
            // so short that the run would not reach the check at the end.
            let b = s.budget();
            assert!(
                b.error().abs() < 1e-11 * (b.rain + b.inflow),
                "{edge:?} {b:?}"
            );
            s.advance(60.0);
        }
        let b = s.budget();
        assert!(
            b.error().abs() < 1e-11 * (b.rain + b.inflow),
            "{edge:?} {b:?}"
        );
        assert!(s.depth().iter().all(|h| *h >= 0.0 && h.is_finite()));
        assert_eq!(s.outflow() > 0.0, edge == Edge::Open, "{b:?}");
    }
}

/// Turning the problem a quarter turn must turn the answer with it.
#[test]
fn x_and_y_are_treated_alike() {
    let n = 40;
    let run = |transpose: bool| {
        let at = |k: usize| {
            let (i, j) = (k % n, k / n);
            if transpose { (j, i) } else { (i, j) }
        };
        let bed: Vec<f64> = (0..n * n)
            .map(|k| {
                let (i, j) = at(k);
                0.05 * i as f64 + 0.3 * (j as f64 * 0.5).sin()
            })
            .collect();
        let h: Vec<f64> = (0..n * n)
            .map(|k| {
                let (i, j) = at(k);
                if i > 25 && j > 10 && j < 20 { 2.0 } else { 0.0 }
            })
            .collect();
        let mut s = Solver::new(n, n, 5.0, &bed, Edges::default()).unwrap();
        s.set_depth(&h).unwrap();
        s.set_manning(0.03);
        s.advance(30.0);
        (0..n * n)
            .map(|k| {
                let (i, j) = at(k);
                s.depth()[j * n + i]
            })
            .collect::<Vec<_>>()
    };
    let (a, b) = (run(false), run(true));
    for (x, y) in a.iter().zip(&b) {
        assert!((x - y).abs() < 1e-9, "{x} {y}");
    }
}

/// Every cell of this hillside is lower than the one uphill, so no water can be held:
/// rain must run off however uneven the slope is.
#[test]
fn an_uneven_steep_hillside_drains() {
    let (n, dx) = (200, 30.0);
    let mut z = 0.0;
    let mut bed: Vec<f64> = (0..n)
        .map(|i| {
            // Drops between 0.3 m and 18 m per cell, in no particular order.
            z += 0.3 + ((i * 7919) % 101) as f64 / 101.0 * ((i * 31) % 7) as f64 * 3.0;
            z
        })
        .collect();
    bed.reverse();
    let edges = Edges {
        east: Edge::Open,
        ..Edges::default()
    };
    let mut s = Solver::new(n, 1, dx, &bed, edges).unwrap();
    s.set_manning(0.05);
    s.add_rain(0.02).unwrap();
    s.advance(24.0 * 3600.0);
    let rained = s.budget().rain;
    let deepest = s.depth().iter().copied().fold(0.0, f64::max);
    println!(
        "left {:.4} of the rain, deepest {deepest:.4} m",
        s.volume() / rained
    );
    assert!(s.volume() < 0.05 * rained, "{}", s.volume() / rained);
    assert!(deepest < 0.01, "{deepest}");
}
