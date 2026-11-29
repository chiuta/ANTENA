//! Sine and cosine integrals `Si(x)` and `Ci(x)` (needed by the analytic dipole formulas).
//!
//! Power series for `x <= 25`, asymptotic expansion above. Reference: Abramowitz & Stegun 5.2.

const EULER_GAMMA: f64 = 0.577_215_664_901_532_9;

/// `Si(x) = integral_0^x sin(t)/t dt`.
pub fn si(x: f64) -> f64 {
    if x < 0.0 {
        return -si(-x);
    }
    if x > 25.0 {
        let (f, g) = fg(x);
        return std::f64::consts::FRAC_PI_2 - f * x.cos() - g * x.sin();
    }
    let (mut term, mut sum) = (x, x);
    let mut n = 0.0;
    loop {
        // term_{n+1} = -term_n * x^2 / ((2n+2)(2n+3)), divided by (2n+3) for the sum
        term *= -x * x / ((2.0 * n + 2.0) * (2.0 * n + 3.0));
        let add = term / (2.0 * n + 3.0);
        sum += add;
        n += 1.0;
        if add.abs() < 1e-17 * sum.abs().max(1.0) && n > 3.0 {
            return sum;
        }
    }
}

/// `Ci(x) = gamma + ln x + integral_0^x (cos t - 1)/t dt`, for `x > 0`.
pub fn ci(x: f64) -> f64 {
    assert!(x > 0.0, "Ci is defined here for x > 0");
    if x > 25.0 {
        let (f, g) = fg(x);
        return f * x.sin() - g * x.cos();
    }
    let mut term = 1.0;
    let mut sum = 0.0;
    let mut n = 0.0;
    loop {
        // term_n = (-1)^n x^(2n) / (2n)!  (n >= 1 used), sum += term_n / (2n)
        term *= -x * x / ((2.0 * n + 1.0) * (2.0 * n + 2.0));
        n += 1.0;
        let add = term / (2.0 * n);
        sum += add;
        if add.abs() < 1e-17 * sum.abs().max(1.0) && n > 3.0 {
            break;
        }
    }
    EULER_GAMMA + x.ln() + sum
}

/// Auxiliary functions f, g for large arguments (A&S 5.2.34-35 asymptotic series).
fn fg(x: f64) -> (f64, f64) {
    let x2 = x * x;
    let f = (1.0 / x) * (1.0 - 2.0 / x2 + 24.0 / (x2 * x2) - 720.0 / (x2 * x2 * x2));
    let g = (1.0 / x2) * (1.0 - 6.0 / x2 + 120.0 / (x2 * x2) - 5040.0 / (x2 * x2 * x2));
    (f, g)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn si_reference_values() {
        // A&S Table 5.1 and the limit Si(inf) = pi/2.
        assert!((si(1.0) - 0.946_083_070_367_183).abs() < 1e-12);
        assert!((si(2.0 * std::f64::consts::PI) - 1.418_151_576_132_628).abs() < 1e-12);
        assert!((si(100.0) - 1.562_225_466_889_056).abs() < 1e-5);
        assert!((si(-1.0) + si(1.0)).abs() < 1e-15);
    }

    #[test]
    fn ci_reference_values() {
        assert!((ci(1.0) - 0.337_403_922_900_968).abs() < 1e-12);
        // Cin(2 pi) = gamma + ln(2 pi) - Ci(2 pi) = 2.43765...: the half-wave dipole constant.
        let two_pi = 2.0 * std::f64::consts::PI;
        let cin = EULER_GAMMA + two_pi.ln() - ci(two_pi);
        // Checked independently against a numerical integral of (1 - cos t)/t.
        assert!((cin - 2.437_653_393).abs() < 1e-8, "{cin}");
        assert!((ci(100.0) + 0.005_148_825_141_0).abs() < 1e-5);
    }

    #[test]
    fn series_and_asymptotics_agree_at_the_switch() {
        assert!((si(24.999) - si(25.001)).abs() < 1e-3);
        assert!((ci(24.999) - ci(25.001)).abs() < 1e-3);
    }
}
