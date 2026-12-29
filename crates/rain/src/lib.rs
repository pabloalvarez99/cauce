//! Rainfall and snow line. No file or network access.

/// A piecewise-linear time series, clamped to its end values.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    points: Vec<(f64, f64)>,
}

impl Series {
    /// `points` are `(seconds, value)`.
    ///
    /// # Panics
    /// If empty or times do not strictly increase.
    pub fn new(points: Vec<(f64, f64)>) -> Self {
        assert!(!points.is_empty(), "empty series");
        assert!(
            points.windows(2).all(|w| w[0].0 < w[1].0),
            "times must increase"
        );
        Self { points }
    }

    pub fn points(&self) -> &[(f64, f64)] {
        &self.points
    }

    pub fn at(&self, t: f64) -> f64 {
        let i = self.points.partition_point(|p| p.0 <= t);
        match i {
            0 => self.points[0].1,
            i if i == self.points.len() => self.points[i - 1].1,
            i => {
                let (a, b) = (self.points[i - 1], self.points[i]);
                a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0)
            }
        }
    }
}

/// How far below the 0 °C level snow typically still reaches the ground, m.
pub const MELT_DEPTH_M: f64 = 300.0;

/// Fraction of precipitation that falls as rain on ground at `elevation`,
/// given the height of the 0 °C isotherm. It goes from 1 to 0 over a 300 m
/// band centred on the snow line, [`MELT_DEPTH_M`] below the isotherm.
pub fn liquid_fraction(elevation: f64, freezing_level: f64) -> f64 {
    let snow_line = freezing_level - MELT_DEPTH_M;
    ((snow_line + 150.0 - elevation) / 300.0).clamp(0.0, 1.0)
}

/// Bilinear interpolation on a regular latitude-longitude lattice.
#[derive(Clone, Debug)]
pub struct Lattice {
    pub south: f64,
    pub west: f64,
    pub step: f64,
    pub rows: usize,
    pub cols: usize,
}

impl Lattice {
    /// The four surrounding points (`row * cols + col`, row 0 = south) and
    /// their weights, which sum to 1. Outside the lattice the edge is used.
    pub fn weights(&self, lon: f64, lat: f64) -> [(usize, f64); 4] {
        let split = |v: f64, n: usize| {
            let v = v.clamp(0.0, (n - 1) as f64);
            let i = (v as usize).min(n.saturating_sub(2));
            (i, (i + 1).min(n - 1), v - i as f64)
        };
        let (c0, c1, fx) = split((lon - self.west) / self.step, self.cols);
        let (r0, r1, fy) = split((lat - self.south) / self.step, self.rows);
        [
            (r0 * self.cols + c0, (1.0 - fx) * (1.0 - fy)),
            (r0 * self.cols + c1, fx * (1.0 - fy)),
            (r1 * self.cols + c0, (1.0 - fx) * fy),
            (r1 * self.cols + c1, fx * fy),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn series_interpolates_and_clamps() {
        let s = Series::new(vec![(0.0, 1.0), (10.0, 3.0)]);
        assert_eq!(
            [s.at(-1.0), s.at(5.0), s.at(10.0), s.at(99.0)],
            [1.0, 2.0, 3.0, 3.0]
        );
    }

    #[test]
    fn snow_line_sits_below_the_isotherm() {
        assert_eq!(liquid_fraction(3000.0, 4300.0), 1.0);
        assert_eq!(liquid_fraction(4000.0, 4300.0), 0.5);
        assert_eq!(liquid_fraction(4300.0, 4300.0), 0.0);
    }

    #[test]
    fn interpolation_reproduces_a_plane() {
        let l = Lattice {
            south: -28.0,
            west: -71.0,
            step: 0.25,
            rows: 5,
            cols: 7,
        };
        let f = |lon: f64, lat: f64| 3.0 * lon - 2.0 * lat;
        let values: Vec<f64> = (0..35)
            .map(|k| f(-71.0 + 0.25 * (k % 7) as f64, -28.0 + 0.25 * (k / 7) as f64))
            .collect();
        for (lon, lat) in [(-70.9, -27.9), (-69.5, -27.0), (-70.13, -27.4)] {
            let v: f64 = l
                .weights(lon, lat)
                .iter()
                .map(|&(i, w)| values[i] * w)
                .sum();
            assert!((v - f(lon, lat)).abs() < 1e-9);
        }
    }
}
