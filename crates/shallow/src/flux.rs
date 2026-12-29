//! Interfaces: hydrostatic reconstruction and the HLLC Riemann flux.
//!
//! Written without branches and over small batches so that the compiler can use
//! SIMD instructions on every target; every lane does the same arithmetic.

pub(crate) const G: f64 = 9.806_65;

/// Interfaces handled together.
pub(crate) const LANES: usize = 8;

pub(crate) type Lane = [f64; LANES];

/// Water on one side of a batch of interfaces, in the frame of the normal.
#[derive(Clone, Copy)]
pub(crate) struct Side {
    pub h: Lane,
    /// Bed elevation.
    pub z: Lane,
    /// Velocity along the normal.
    pub un: Lane,
    /// Velocity across the normal.
    pub ut: Lane,
}

/// What crosses a batch of interfaces.
pub(crate) struct Flux {
    pub mass: Lane,
    /// Normal momentum as seen by the cell on the low side, bed step included.
    pub low: Lane,
    /// Normal momentum as seen by the cell on the high side, bed step included.
    pub high: Lane,
    pub tangential: Lane,
}

#[inline(always)]
pub(crate) fn interface(l: &Side, r: &Side, dry: f64) -> Flux {
    let mut out = Flux {
        mass: [0.0; LANES],
        low: [0.0; LANES],
        high: [0.0; LANES],
        tangential: [0.0; LANES],
    };
    for i in 0..LANES {
        let (zl, zr) = (l.z[i], r.z[i]);
        let (wl, wr) = (l.h[i] + zl, r.h[i] + zr);
        let z = larger(zl, zr).min(smaller(wl, wr));
        let hl = larger(smaller(wl - z, l.h[i]), 0.0);
        let hr = larger(smaller(wr - z, r.h[i]), 0.0);
        let (ul, ur) = (l.un[i], r.un[i]);

        let (wet_l, wet_r) = (hl > dry, hr > dry);
        let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
        let us = 0.5 * (ul + ur) + cl - cr;
        let cs = larger(0.5 * (cl + cr) + 0.25 * (ul - ur), 0.0);
        // Wave speeds, with the exact front speed next to a dry side.
        let sl = if !wet_l {
            ur - 2.0 * cr
        } else if !wet_r {
            ul - cl
        } else {
            smaller(ul - cl, us - cs)
        };
        let sr = if !wet_l {
            ur + cr
        } else if !wet_r {
            ul + 2.0 * cl
        } else {
            larger(ur + cr, us + cs)
        };
        let (ql, qr) = (hl * ul, hr * ur);
        let (pl, pr) = (ql * ul + 0.5 * G * hl * hl, qr * ur + 0.5 * G * hr * hr);
        // Clamping the speeds to zero turns the HLL average into the upwind flux.
        let (a, b) = (smaller(sl, 0.0), larger(sr, 0.0));
        let w = if b > a { 1.0 / (b - a) } else { 0.0 };
        let any = wet_l || wet_r;
        let mass = if any {
            (b * ql - a * qr + a * b * (hr - hl)) * w
        } else {
            0.0
        };
        let momentum = if any {
            (b * pl - a * pr + a * b * (qr - ql)) * w
        } else {
            0.0
        };
        // The contact wave decides which side's cross velocity is carried. Its
        // denominator changes sign when a film below `dry` meets a fast flow.
        let den = hr * (ur - sr) - hl * (ul - sl);
        let num = sl * hr * (ur - sr) - sr * hl * (ul - sl);
        let star = if den == 0.0 { 0.0 } else { num / den };
        out.mass[i] = mass;
        out.low[i] = momentum + 0.5 * G * (l.h[i] + hl) * (z - zl);
        out.high[i] = momentum + 0.5 * G * (r.h[i] + hr) * (z - zr);
        out.tangential[i] = mass * if star >= 0.0 { l.ut[i] } else { r.ut[i] };
    }
    out
}

// `f64::min` and `max` carry NaN rules that block vectorisation.
#[inline(always)]
pub(crate) fn smaller(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}

#[inline(always)]
pub(crate) fn larger(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}
