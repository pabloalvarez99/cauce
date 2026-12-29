//! The few functions whose results must not depend on the platform's libm.

/// Cube root of a non-negative number, identical on every target.
///
/// `f64::cbrt` comes from the system library natively and from another one in WASM.
pub fn cbrt(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    // Dividing the exponent by three gives a few correct digits; Newton does the rest.
    let mut y = f64::from_bits(x.to_bits() / 3 + 0x2A9F_7893_0000_0000);
    for _ in 0..5 {
        y -= (y - x / (y * y)) / 3.0;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::cbrt;

    #[test]
    fn matches_the_cube() {
        assert_eq!(cbrt(0.0), 0.0);
        let mut x = 1e-12;
        while x < 1e9 {
            let y = cbrt(x);
            assert!((y * y * y / x - 1.0).abs() < 1e-14, "{x}");
            x *= 1.37;
        }
    }
}
