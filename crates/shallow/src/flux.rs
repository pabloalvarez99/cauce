//! One interface: hydrostatic reconstruction and the HLLC Riemann flux.

pub(crate) const G: f64 = 9.806_65;

/// Water on one side of an interface, in the frame of the interface normal.
#[derive(Clone, Copy)]
pub(crate) struct Side {
    pub h: f64,
    /// Bed elevation.
    pub z: f64,
    /// Velocity along the normal.
    pub un: f64,
    /// Velocity across the normal.
    pub ut: f64,
}

/// What crosses an interface.
pub(crate) struct Flux {
    pub mass: f64,
    /// Normal momentum as seen by the cell on the low side, bed step included.
    pub low: f64,
    /// Normal momentum as seen by the cell on the high side, bed step included.
    pub high: f64,
    pub tangential: f64,
}

#[inline]
pub(crate) fn interface(l: Side, r: Side, dry: f64) -> Flux {
    let (wl, wr) = (l.h + l.z, r.h + r.z);
    let z = l.z.max(r.z).min(wl.min(wr));
    let hl = (wl - z).min(l.h).max(0.0);
    let hr = (wr - z).min(r.h).max(0.0);
    let (mass, momentum, tangential) = hllc(hl, l.un, l.ut, hr, r.un, r.ut, dry);
    Flux {
        mass,
        low: momentum + 0.5 * G * (l.h + hl) * (z - l.z),
        high: momentum + 0.5 * G * (r.h + hr) * (z - r.z),
        tangential,
    }
}

#[inline]
fn hllc(hl: f64, ul: f64, vl: f64, hr: f64, ur: f64, vr: f64, dry: f64) -> (f64, f64, f64) {
    let (wet_l, wet_r) = (hl > dry, hr > dry);
    if !wet_l && !wet_r {
        return (0.0, 0.0, 0.0);
    }
    let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
    let (sl, sr) = if !wet_l {
        (ur - 2.0 * cr, ur + cr)
    } else if !wet_r {
        (ul - cl, ul + 2.0 * cl)
    } else {
        let us = 0.5 * (ul + ur) + cl - cr;
        let cs = (0.5 * (cl + cr) + 0.25 * (ul - ur)).max(0.0);
        ((ul - cl).min(us - cs), (ur + cr).max(us + cs))
    };
    let (ql, qr) = (hl * ul, hr * ur);
    let (pl, pr) = (ql * ul + 0.5 * G * hl * hl, qr * ur + 0.5 * G * hr * hr);
    let (mass, momentum) = if sl >= 0.0 {
        (ql, pl)
    } else if sr <= 0.0 {
        (qr, pr)
    } else {
        let w = 1.0 / (sr - sl);
        (
            (sr * ql - sl * qr + sl * sr * (hr - hl)) * w,
            (sr * pl - sl * pr + sl * sr * (qr - ql)) * w,
        )
    };
    // The contact wave decides which side's cross velocity is carried.
    let den = hr * (ur - sr) - hl * (ul - sl);
    let star = if den == 0.0 {
        0.0
    } else {
        (sl * hr * (ur - sr) - sr * hl * (ul - sl)) / den
    };
    let vt = if star >= 0.0 { vl } else { vr };
    (mass, momentum, mass * vt)
}
