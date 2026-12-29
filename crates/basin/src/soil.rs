//! Soil texture and Green-Ampt infiltration.

/// Green-Ampt parameters of a soil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Soil {
    /// Saturated hydraulic conductivity, m/s.
    pub conductivity: f64,
    /// Wetting front suction head, m.
    pub suction: f64,
    /// Effective porosity, m3/m3.
    pub porosity: f64,
}

/// USDA texture classes with Green-Ampt parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Texture {
    Sand,
    LoamySand,
    SandyLoam,
    Loam,
    SiltLoam,
    SandyClayLoam,
    ClayLoam,
    SiltyClayLoam,
    SandyClay,
    SiltyClay,
    Clay,
}

impl Texture {
    /// USDA soil texture triangle from mass fractions in percent. The silt
    /// class has no Green-Ampt parameters of its own and joins silt loam.
    pub fn classify(sand: f64, clay: f64) -> Self {
        let silt = 100.0 - sand - clay;
        if clay >= 40.0 && silt >= 40.0 {
            Self::SiltyClay
        } else if clay >= 40.0 && sand <= 45.0 {
            Self::Clay
        } else if clay >= 35.0 && sand > 45.0 {
            Self::SandyClay
        } else if clay >= 27.0 && sand <= 20.0 {
            Self::SiltyClayLoam
        } else if clay >= 27.0 && sand <= 45.0 {
            Self::ClayLoam
        } else if clay >= 20.0 && silt < 28.0 && sand > 45.0 {
            Self::SandyClayLoam
        } else if silt >= 50.0 {
            Self::SiltLoam
        } else if clay >= 7.0 && silt >= 28.0 && sand <= 52.0 {
            Self::Loam
        } else if silt + 1.5 * clay < 15.0 {
            Self::Sand
        } else if silt + 2.0 * clay < 30.0 {
            Self::LoamySand
        } else {
            Self::SandyLoam
        }
    }

    /// Class means from Rawls, Brakensiek & Miller (1983), J. Hydraul. Eng.
    /// 109(1), table 2.
    pub fn soil(self) -> Soil {
        // (K in cm/h, suction in cm, effective porosity)
        let (k, psi, theta) = match self {
            Self::Sand => (11.78, 4.95, 0.417),
            Self::LoamySand => (2.99, 6.13, 0.401),
            Self::SandyLoam => (1.09, 11.01, 0.412),
            Self::Loam => (0.34, 8.89, 0.434),
            Self::SiltLoam => (0.65, 16.68, 0.486),
            Self::SandyClayLoam => (0.15, 21.85, 0.330),
            Self::ClayLoam => (0.10, 20.88, 0.309),
            Self::SiltyClayLoam => (0.10, 27.30, 0.432),
            Self::SandyClay => (0.06, 23.90, 0.321),
            Self::SiltyClay => (0.05, 29.22, 0.423),
            Self::Clay => (0.03, 31.63, 0.385),
        };
        Soil {
            conductivity: k / 100.0 / 3600.0,
            suction: psi / 100.0,
            porosity: theta,
        }
    }
}

/// Infiltration state of one column of soil.
#[derive(Clone, Copy, Debug)]
pub struct GreenAmpt {
    conductivity: f64,
    /// Suction head times moisture deficit, m.
    drive: f64,
    /// Cumulative infiltration, m.
    infiltrated: f64,
}

impl GreenAmpt {
    /// `saturation` is the initial effective saturation, 0 (dry) to 1.
    pub fn new(soil: Soil, saturation: f64) -> Self {
        Self {
            conductivity: soil.conductivity,
            drive: soil.suction * soil.porosity * (1.0 - saturation.clamp(0.0, 1.0)),
            infiltrated: 0.0,
        }
    }

    pub fn infiltrated(&self) -> f64 {
        self.infiltrated
    }

    /// Rain at a steady `rate` (m/s) for `dt` seconds. Returns the depth that
    /// soaks in (m); the rest is runoff. Exact for a constant rate, including
    /// the moment the surface ponds inside the step.
    pub fn step(&mut self, rate: f64, dt: f64) -> f64 {
        let k = self.conductivity;
        let supply = rate.max(0.0) * dt;
        let before = self.infiltrated;
        if rate <= k {
            self.infiltrated += supply;
            return supply;
        }
        // The surface ponds once cumulative infiltration reaches this depth.
        let ponding = k * self.drive / (rate - k);
        let mut start = before;
        let mut left = dt;
        if start < ponding {
            let until = (ponding - start) / rate;
            if until >= dt {
                self.infiltrated += supply;
                return supply;
            }
            start = ponding;
            left -= until;
        }
        self.infiltrated = ponded(start, k, self.drive, left).min(before + supply);
        self.infiltrated - before
    }
}

/// Solves `F - F0 - D ln((F + D) / (F0 + D)) = K t` for `F`.
fn ponded(f0: f64, k: f64, d: f64, t: f64) -> f64 {
    if d <= 0.0 {
        return f0 + k * t;
    }
    // The left side is convex and increasing in F; starting above the root,
    // Newton descends onto it monotonically.
    let mut f = f0 + k * t + (2.0 * d * k * t).sqrt() + 1e-12;
    for _ in 0..60 {
        let g = f - f0 - d * ((f - f0) / (f0 + d)).ln_1p() - k * t;
        let next = f - g * (f + d) / f;
        if (f - next).abs() <= 1e-15 {
            return next;
        }
        f = next;
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agrees_with_a_finely_stepped_reference() {
        for texture in [Texture::SandyLoam, Texture::Loam, Texture::Clay] {
            let soil = texture.soil();
            let drive = soil.suction * soil.porosity * 0.7;
            let rate: f64 = 30.0e-3 / 3600.0;
            // Reference: infiltrate at min(rate, capacity), tiny explicit steps.
            let (mut f, dt) = (0.0f64, 0.01);
            for _ in 0..720_000 {
                let capacity = if f > 0.0 {
                    soil.conductivity * (1.0 + drive / f)
                } else {
                    f64::INFINITY
                };
                f += rate.min(capacity) * dt;
            }
            let mut model = GreenAmpt::new(soil, 0.3);
            for _ in 0..8 {
                model.step(rate, 900.0);
            }
            let got = model.infiltrated();
            assert!((got - f).abs() < 2e-5 * f, "{texture:?}: {got} vs {f}");
        }
    }

    #[test]
    fn step_length_does_not_matter_and_never_exceeds_the_rain() {
        let soil = Texture::SandyLoam.soil();
        let rate = 40.0e-3 / 3600.0;
        let mut one = GreenAmpt::new(soil, 0.1);
        let mut many = GreenAmpt::new(soil, 0.1);
        let all = one.step(rate, 7200.0);
        let sum: f64 = (0..720).map(|_| many.step(rate, 10.0)).sum();
        assert!((all - sum).abs() < 1e-12, "{all} {sum}");
        assert!(all > 0.0 && all < rate * 7200.0);
    }

    #[test]
    fn light_rain_all_soaks_in() {
        let mut g = GreenAmpt::new(Texture::SandyLoam.soil(), 0.0);
        let rate = 2.0e-3 / 3600.0;
        assert_eq!(g.step(rate, 86_400.0), rate * 86_400.0);
    }

    #[test]
    fn triangle_corners() {
        assert_eq!(Texture::classify(92.0, 3.0), Texture::Sand);
        assert_eq!(Texture::classify(65.0, 10.0), Texture::SandyLoam);
        assert_eq!(Texture::classify(40.0, 20.0), Texture::Loam);
        assert_eq!(Texture::classify(20.0, 15.0), Texture::SiltLoam);
        assert_eq!(Texture::classify(20.0, 60.0), Texture::Clay);
    }
}
