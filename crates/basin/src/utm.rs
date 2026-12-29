//! Inverse transverse Mercator on WGS 84, south hemisphere (Krüger series).

/// Longitude and latitude in degrees of a point in UTM zone `zone` south.
pub fn utm_south_to_lonlat(easting: f64, northing: f64, zone: u8) -> (f64, f64) {
    const A: f64 = 6_378_137.0;
    const F: f64 = 1.0 / 298.257_223_563;
    const K0: f64 = 0.9996;
    let n = F / (2.0 - F);
    let (n2, n3) = (n * n, n * n * n);
    let radius = A / (1.0 + n) * (1.0 + n2 / 4.0 + n2 * n2 / 64.0);
    let xi = (northing - 10_000_000.0) / (K0 * radius);
    let eta = (easting - 500_000.0) / (K0 * radius);
    let beta = [
        n / 2.0 - 2.0 / 3.0 * n2 + 37.0 / 96.0 * n3,
        n2 / 48.0 + n3 / 15.0,
        17.0 / 480.0 * n3,
    ];
    let delta = [
        2.0 * n - 2.0 / 3.0 * n2 - 2.0 * n3,
        7.0 / 3.0 * n2 - 8.0 / 5.0 * n3,
        56.0 / 15.0 * n3,
    ];
    let (mut xi1, mut eta1) = (xi, eta);
    for (i, b) in beta.iter().enumerate() {
        let j = 2.0 * (i + 1) as f64;
        xi1 -= b * (j * xi).sin() * (j * eta).cosh();
        eta1 -= b * (j * xi).cos() * (j * eta).sinh();
    }
    let chi = (xi1.sin() / eta1.cosh()).asin();
    let mut lat = chi;
    for (i, d) in delta.iter().enumerate() {
        lat += d * (2.0 * (i + 1) as f64 * chi).sin();
    }
    let meridian = f64::from(zone) * 6.0 - 183.0;
    let lon = meridian + eta1.sinh().atan2(xi1.cos()).to_degrees();
    (lon, lat.to_degrees())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference values from PROJ (`gdaltransform -s_srs EPSG:32719`).
    #[test]
    fn matches_proj() {
        for (e, n, lon, lat) in REFERENCE {
            let got = utm_south_to_lonlat(e, n, 19);
            assert!(
                (got.0 - lon).abs() < 1e-7 && (got.1 - lat).abs() < 1e-7,
                "{got:?}"
            );
        }
    }

    const REFERENCE: [(f64, f64, f64, f64); 3] = [
        (338500.0, 7084500.0, -70.618446967, -26.350382203),
        (500000.0, 6100000.0, -69.000000000, -35.243077712),
        (610000.0, 6950000.0, -67.885671578, -27.569407185),
    ];
}
