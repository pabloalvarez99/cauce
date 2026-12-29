//! Travel-time (distributed unit hydrograph) routing of excess rain.

/// Accumulates runoff into an outlet hydrograph with a fixed time step.
#[derive(Clone, Debug)]
pub struct Hydrograph {
    pub dt: f64,
    /// Volume arriving in each interval, m3.
    pub volume: Vec<f64>,
}

impl Hydrograph {
    pub fn new(dt: f64, steps: usize) -> Self {
        Self {
            dt,
            volume: vec![0.0; steps],
        }
    }

    /// Water that left a cell in the interval starting at `time` and needs
    /// `travel` seconds to reach the outlet. It is split between the two
    /// intervals it overlaps; what arrives after the end is dropped.
    pub fn add(&mut self, time: f64, travel: f64, volume: f64) {
        let at = (time + travel) / self.dt;
        let i = at.floor();
        let late = at - i;
        for (step, share) in [(i as usize, 1.0 - late), (i as usize + 1, late)] {
            if let Some(v) = self.volume.get_mut(step) {
                *v += volume * share;
            }
        }
    }

    /// Mean discharge of each interval, m3/s.
    pub fn discharge(&self) -> Vec<f64> {
        self.volume.iter().map(|v| v / self.dt).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pulse_arrives_late_and_whole() {
        let mut h = Hydrograph::new(100.0, 10);
        h.add(0.0, 250.0, 500.0);
        assert_eq!(h.discharge()[2], 2.5);
        assert_eq!(h.discharge()[3], 2.5);
        assert_eq!(h.volume.iter().sum::<f64>(), 500.0);
    }
}
