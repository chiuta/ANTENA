//! Parallel thin-wire dipoles with sinusoidal current: impedance matrix (induced-EMF method),
//! far-field pattern, directivity and the classic Yagi-Uda arrangement.
//!
//! This is an *analytic reference model*, not the NEC-2 method-of-moments solver planned for this
//! project: it assumes a sinusoidal current `I(z) = sin(k(l-|z|)) / sin(kl)` on each element
//! (terminal current 1 A) and straight, parallel, centre-fed elements along `z`. It is exact for the
//! thin-wire cases it is checked against and is meant to give the future solver published numbers
//! to reproduce. Equations: King (Linear Antennas), Balanis (Antenna Theory, ch. 4 and 8),
//! Kraus (Antennas), all public textbooks.

use crate::complex::{C64, solve};
use std::f64::consts::PI;

/// Free-space wave impedance, ohms.
pub const ETA: f64 = 376.730_313_668;

/// One centre-fed element along the z axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Element {
    /// Total length in wavelengths.
    pub length: f64,
    /// Wire radius in wavelengths.
    pub radius: f64,
    /// Position `(x, y, z)` of the feed point, in wavelengths.
    pub pos: [f64; 3],
}

impl Element {
    pub fn new(length: f64, radius: f64, x: f64) -> Element {
        Element {
            length,
            radius,
            pos: [x, 0.0, 0.0],
        }
    }
}

/// `E_z` (volts per metre, `lambda = 1` units: coordinates in wavelengths) produced at cylindrical
/// distance `rho` and height `z` by a centred sinusoidal element of half-length `l` carrying unit
/// terminal current. King's closed form: three spherical-wave terms from the two ends and centre.
fn ez(l: f64, rho: f64, z: f64) -> C64 {
    let k = 2.0 * PI;
    let r1 = (rho * rho + (z - l).powi(2)).sqrt();
    let r2 = (rho * rho + (z + l).powi(2)).sqrt();
    let r0 = (rho * rho + z * z).sqrt();
    let im = 1.0 / (k * l).sin();
    let t = C64::cis(-k * r1).scale(1.0 / r1) + C64::cis(-k * r2).scale(1.0 / r2)
        - C64::cis(-k * r0).scale(2.0 * (k * l).cos() / r0);
    // -j * eta * Im / (4 pi) * t  (distances in wavelengths: 1/r carries 1/lambda, handled by caller)
    (C64::new(0.0, -1.0) * t).scale(ETA * im / (4.0 * PI))
}

/// Mutual impedance `Z_mn` (ohms) between two elements by the induced-EMF method: the field of `n`
/// is integrated against the current of `m`. For `m == n` the field is taken on the wire surface
/// (radius `a`), which gives the self impedance.
pub fn impedance(m: &Element, n: &Element) -> C64 {
    let k = 2.0 * PI;
    let lm = m.length / 2.0;
    let ln = n.length / 2.0;
    let dx = m.pos[0] - n.pos[0];
    let dy = m.pos[1] - n.pos[1];
    let dz0 = m.pos[2] - n.pos[2];
    let same = dx == 0.0 && dy == 0.0 && dz0 == 0.0;
    let rho = if same {
        n.radius
    } else {
        (dx * dx + dy * dy).sqrt().max(n.radius)
    };
    // Simpson integration over the current of m; the integrand has a kink at z = 0 (|z|), so
    // integrate the two halves separately (the end points are smooth).
    let steps = 800usize;
    let mut total = C64::ZERO;
    for half in [-1.0f64, 1.0] {
        let h = lm / steps as f64;
        for i in 0..=steps {
            let zl = h * i as f64; // distance from the centre of m, 0..lm
            let w = if i == 0 || i == steps {
                1.0
            } else if i % 2 == 1 {
                4.0
            } else {
                2.0
            };
            let z = half * zl;
            let cur = (k * (lm - zl)).sin() / (k * lm).sin();
            total = total + ez(ln, rho, z + dz0).scale(cur * w * h / 3.0);
        }
    }
    // V = -integral(E . I) dz ; Z = V / I_terminal(=1)
    -total
}

/// Far-field element factor (unitless) of a centred sinusoidal element, for unit *terminal* current.
fn element_factor(l: f64, theta: f64) -> f64 {
    let k = 2.0 * PI;
    let s = theta.sin();
    if s.abs() < 1e-9 {
        return 0.0;
    }
    ((k * l * theta.cos()).cos() - (k * l).cos()) / (s * (k * l).sin())
}

/// An array of parallel elements with terminal currents.
#[derive(Debug, Clone)]
pub struct Array {
    pub elements: Vec<Element>,
    /// Terminal currents in amperes (complex).
    pub currents: Vec<C64>,
}

impl Array {
    /// Full impedance matrix.
    pub fn impedance_matrix(elements: &[Element]) -> Vec<Vec<C64>> {
        elements
            .iter()
            .map(|m| elements.iter().map(|n| impedance(m, n)).collect())
            .collect()
    }

    /// Element 0 is driven with 1 V; every other element is a short-circuited parasitic element
    /// (zero voltage at its terminals). Returns the array with solved currents.
    pub fn parasitic(elements: Vec<Element>) -> Option<Array> {
        let z = Array::impedance_matrix(&elements);
        let mut v = vec![C64::ZERO; elements.len()];
        v[0] = C64::ONE;
        let currents = solve(z, v)?;
        Some(Array { elements, currents })
    }

    /// Input impedance seen at element 0.
    pub fn input_impedance(&self) -> C64 {
        C64::ONE / self.currents[0]
    }

    /// Power radiated per unit `|I|^2` convention: `P_in = 1/2 Re(V I*)` with `V0 = 1`.
    pub fn input_power(&self) -> f64 {
        0.5 * self.currents[0].conj().re
    }

    /// Far-field amplitude (arbitrary common constant) in direction `(theta, phi)` radians.
    pub fn field(&self, theta: f64, phi: f64) -> C64 {
        let k = 2.0 * PI;
        let (st, ct) = theta.sin_cos();
        let (sp, cp) = phi.sin_cos();
        let mut sum = C64::ZERO;
        for (e, &i) in self.elements.iter().zip(&self.currents) {
            let ph = k * (e.pos[0] * st * cp + e.pos[1] * st * sp + e.pos[2] * ct);
            sum = sum + (i * C64::cis(ph)).scale(element_factor(e.length / 2.0, theta));
        }
        sum
    }

    /// Radiation intensity in W per steradian: `U = eta/(8 pi^2) |sum I f|^2`.
    pub fn intensity(&self, theta: f64, phi: f64) -> f64 {
        ETA / (8.0 * PI * PI) * self.field(theta, phi).norm_sqr()
    }

    /// Total radiated power by numerical integration over the sphere, watts.
    pub fn radiated_power(&self) -> f64 {
        let (nt, np) = (180usize, 360usize);
        let (dt, dp) = (PI / nt as f64, 2.0 * PI / np as f64);
        let mut p = 0.0;
        for it in 0..nt {
            let t = (it as f64 + 0.5) * dt;
            for ip in 0..np {
                let f = (ip as f64 + 0.5) * dp;
                p += self.intensity(t, f) * t.sin() * dt * dp;
            }
        }
        p
    }

    /// Directivity (linear) in direction `(theta, phi)`.
    pub fn directivity(&self, theta: f64, phi: f64) -> f64 {
        4.0 * PI * self.intensity(theta, phi) / self.radiated_power()
    }

    /// Maximum directivity over a 1-degree grid, with its direction `(theta, phi)`.
    pub fn max_directivity(&self) -> (f64, f64, f64) {
        let p = self.radiated_power();
        let mut best = (0.0, 0.0, 0.0);
        for it in 1..180 {
            for ip in 0..360 {
                let (t, f) = ((it as f64).to_radians(), (ip as f64).to_radians());
                let u = self.intensity(t, f);
                if u > best.0 {
                    best = (u, t, f);
                }
            }
        }
        (4.0 * PI * best.0 / p, best.1, best.2)
    }
}

/// Convert a linear power ratio to decibels.
pub fn db(x: f64) -> f64 {
    10.0 * x.log10()
}

/// Closed-form mutual impedance of two parallel side-by-side half-wave dipoles `d` wavelengths
/// apart (Balanis, Antenna Theory, eq. 8-68; Kraus). Uses the sinusoidal-current assumption.
pub fn mutual_half_wave_side_by_side(d: f64) -> C64 {
    use crate::special::{ci, si};
    let k = 2.0 * PI;
    let l = 0.5;
    let u0 = k * d;
    let u1 = k * ((d * d + l * l).sqrt() + l);
    let u2 = k * ((d * d + l * l).sqrt() - l);
    let c = ETA / (4.0 * PI);
    let r = c * (2.0 * ci(u0) - ci(u1) - ci(u2));
    let x = -c * (2.0 * si(u0) - si(u1) - si(u2));
    C64::new(r, x)
}

/// Self impedance of a thin half-wave dipole in the sinusoidal-current approximation:
/// `R = eta/(4 pi) Cin(2 pi)`, `X = eta/(4 pi) Si(2 pi)` (the classic 73.1 + j42.5 ohm).
pub fn half_wave_self_impedance() -> C64 {
    use crate::special::{ci, si};
    let g = 0.577_215_664_901_532_9;
    let t = 2.0 * PI;
    let c = ETA / (4.0 * PI);
    C64::new(c * (g + t.ln() - ci(t)), c * si(t))
}

/// An illustrative three-element Yagi-Uda (reflector, driven, director) at the given element
/// radius (wavelengths). Spacings and lengths are *illustrative, not optimised*.
pub fn yagi3_example(radius: f64) -> Array {
    let els = vec![
        Element::new(0.47, radius, 0.0),   // driven
        Element::new(0.49, radius, -0.20), // reflector
        Element::new(0.43, radius, 0.20),  // director
    ];
    Array::parasitic(els).expect("non-singular impedance matrix")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn half(radius: f64, x: f64) -> Element {
        Element::new(0.5, radius, x)
    }

    #[test]
    fn closed_form_self_impedance_is_the_classic_value() {
        let z = half_wave_self_impedance();
        assert!((z.re - 73.13).abs() < 0.07, "{z:?}"); // 73.08 with eta = 376.73
        assert!((z.im - 42.55).abs() < 0.07, "{z:?}");
    }

    #[test]
    fn numeric_self_impedance_matches_theory() {
        // Thin wire (a = 1e-4 lambda): resistance independent of radius, reactance close to 42.5.
        let z = impedance(&half(1e-4, 0.0), &half(1e-4, 0.0));
        assert!((z.re - 73.1).abs() < 0.5, "{z:?}");
        assert!((z.im - 42.5).abs() < 2.0, "{z:?}");
    }

    #[test]
    fn mutual_impedance_numeric_matches_closed_form() {
        for d in [0.1, 0.25, 0.5, 0.75, 1.0] {
            let n = impedance(&half(1e-4, 0.0), &half(1e-4, d));
            let c = mutual_half_wave_side_by_side(d);
            assert!((n.re - c.re).abs() < 0.3, "d={d}: {n:?} vs {c:?}");
            assert!((n.im - c.im).abs() < 0.3, "d={d}: {n:?} vs {c:?}");
        }
    }

    #[test]
    fn mutual_impedance_classic_values_and_limit() {
        // Kraus / Balanis table (printed with eta = 120 pi): half-wave dipoles side by side at
        // 0.5 lambda -> -12.5 - j29.9 ohm.
        let z = mutual_half_wave_side_by_side(0.5);
        assert!(
            (z.re + 12.5).abs() < 0.1 && (z.im + 29.9).abs() < 0.1,
            "{z:?}"
        );
        // Limit d -> 0: the mutual impedance tends to the self impedance.
        let z0 = mutual_half_wave_side_by_side(1e-4);
        let s = half_wave_self_impedance();
        assert!((z0 - s).abs() < 0.05, "{z0:?} vs {s:?}");
    }

    #[test]
    fn dipole_pattern_numbers() {
        // Half-wave dipole: D = 1.641 (2.15 dBi), Rrad = 73.1 ohm, HPBW = 78 degrees.
        let d = Array {
            elements: vec![half(1e-4, 0.0)],
            currents: vec![C64::ONE],
        };
        let p = d.radiated_power();
        let rr = 2.0 * p; // I = 1 A at the terminals = current maximum for a half-wave dipole
        assert!((rr - 73.1).abs() < 0.3, "{rr}");
        let (dmax, theta, _) = d.max_directivity();
        assert!((dmax - 1.641).abs() < 0.005, "{dmax}");
        assert!((db(dmax) - 2.15).abs() < 0.01);
        assert!((theta - PI / 2.0).abs() < 1e-9);
        // -3 dB points of the power pattern near 51 and 129 degrees (78 degree beamwidth).
        let u = |deg: f64| d.intensity(deg.to_radians(), 0.0) / d.intensity(PI / 2.0, 0.0);
        assert!((u(51.0) - 0.5).abs() < 0.01, "{}", u(51.0));
        assert!((u(129.0) - 0.5).abs() < 0.01);
    }

    #[test]
    fn short_and_full_wave_dipoles() {
        // Short dipole D = 1.5; full-wave dipole D ~ 2.41 (3.82 dBi) for a sinusoidal current.
        let mk = |l: f64| Array {
            elements: vec![Element::new(l, 1e-4, 0.0)],
            currents: vec![C64::ONE],
        };
        let short = mk(0.02).max_directivity().0;
        assert!((short - 1.5).abs() < 0.01, "{short}");
        let full = mk(1.0 - 1e-3).max_directivity().0; // sin(kl) = 0 exactly at 1.0
        assert!((full - 2.41).abs() < 0.03, "{full}");
    }

    #[test]
    fn energy_balance_for_the_yagi() {
        // Power from the impedance matrix must equal the power found by integrating the far field.
        let y = yagi3_example(0.002);
        let pin = y.input_power();
        let prad = y.radiated_power();
        assert!((pin - prad).abs() / pin < 0.01, "{pin} vs {prad}");
    }

    #[test]
    fn energy_balance_for_two_driven_style_elements() {
        // Same check with a very different geometry: staggered elements at one wavelength.
        let mut b = Element::new(0.5, 1e-3, 0.3);
        b.pos[2] = 0.1;
        let y = Array::parasitic(vec![half(1e-3, 0.0), b]).unwrap();
        let (pin, prad) = (y.input_power(), y.radiated_power());
        assert!((pin - prad).abs() / pin < 0.01, "{pin} vs {prad}");
    }

    #[test]
    fn reciprocity() {
        let a = half(1e-3, 0.0);
        let b = Element::new(0.45, 1e-3, 0.15);
        let (z1, z2) = (impedance(&a, &b), impedance(&b, &a));
        assert!((z1 - z2).abs() < 0.2, "{z1:?} {z2:?}");
    }

    #[test]
    fn yagi_has_gain_and_front_to_back() {
        let y = yagi3_example(0.002);
        let (dmax, theta, phi) = y.max_directivity();
        // Beam points along +x (towards the director): theta = 90, phi = 0.
        assert!(
            (theta - PI / 2.0).abs() < 0.03 && phi.abs() < 0.03,
            "{theta} {phi}"
        );
        assert!(db(dmax) > 6.5, "{} dBi", db(dmax));
        let fb = y.intensity(PI / 2.0, 0.0) / y.intensity(PI / 2.0, PI);
        assert!(db(fb) > 5.0, "{} dB", db(fb));
        // A bare dipole has no front-to-back ratio at all.
        let d = Array::parasitic(vec![Element::new(0.47, 0.002, 0.0)]).unwrap();
        let fb0 = d.intensity(PI / 2.0, 0.0) / d.intensity(PI / 2.0, PI);
        assert!((fb0 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn parasitic_elements_far_away_do_not_matter() {
        let one = Array::parasitic(vec![half(1e-3, 0.0)]).unwrap();
        let two = Array::parasitic(vec![half(1e-3, 0.0), half(1e-3, 40.0)]).unwrap();
        let (a, b) = (one.input_impedance(), two.input_impedance());
        assert!((a - b).abs() < 0.5, "{a:?} {b:?}");
    }
}
