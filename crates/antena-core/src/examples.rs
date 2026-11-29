//! Classic antenna examples (half-wave dipole, three-element Yagi, J-pole) with a summary report
//! and polar radiation diagrams as SVG. See `array.rs` for the model and its validation.

use crate::array::{Array, Element, db, yagi3_example};
use crate::complex::C64;
use crate::wavelength_m;
use std::f64::consts::PI;
use std::fmt::Write;

/// Names accepted by [`report`].
pub const EXAMPLES: [&str; 3] = ["dipole", "yagi3", "jpole"];

/// J-pole dimensions from the textbook arrangement: a half-wave radiator on top of a quarter-wave
/// matching stub (total three quarters of a wavelength), shortened by a velocity factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JPole {
    pub radiator_m: f64,
    pub stub_m: f64,
    pub total_m: f64,
}

/// J-pole lengths for `freq_mhz` with velocity factor `vf` (0.90..=1.0; 0.95 is a common start).
pub fn jpole_dimensions(freq_mhz: f64, vf: f64) -> JPole {
    let lambda = wavelength_m(freq_mhz) * vf;
    JPole {
        radiator_m: lambda / 2.0,
        stub_m: lambda / 4.0,
        total_m: lambda * 0.75,
    }
}

/// Polar cut of the normalised power pattern, one sample per degree.
#[derive(Debug, Clone)]
pub struct Cut {
    pub title: String,
    /// Power relative to the maximum of the whole array, in dB (<= 0), index = angle in degrees.
    pub db: Vec<f64>,
}

/// Which plane to cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
    /// Plane containing the element axis (x-z plane); angle 0 = +x (boom direction), 90 = +z.
    E,
    /// Plane perpendicular to the elements (x-y plane); angle 0 = +x.
    H,
}

/// Sample a cut of `array`, normalised to the array's peak intensity.
pub fn cut(array: &Array, plane: Plane) -> Cut {
    let peak = {
        let (d, t, p) = array.max_directivity();
        let _ = d;
        array.intensity(t, p)
    };
    let db: Vec<f64> = (0..360)
        .map(|a| {
            let psi = (a as f64).to_radians();
            let u = match plane {
                Plane::H => array.intensity(PI / 2.0, psi),
                // Angle measured from +x towards +z: direction (cos psi, 0, sin psi).
                Plane::E => {
                    // Direction (cos psi, 0, sin psi): polar angle from +z, azimuth 0 or 180.
                    let (x, z) = (psi.cos(), psi.sin());
                    let phi = if x >= 0.0 { 0.0 } else { PI };
                    array.intensity((x.abs().atan2(z)).clamp(1e-9, PI - 1e-9), phi)
                }
            };
            db_floor(u / peak)
        })
        .collect();
    let title = match plane {
        Plane::E => "E-plane (x-z)",
        Plane::H => "H-plane (x-y)",
    };
    Cut {
        title: title.to_string(),
        db,
    }
}

fn db_floor(ratio: f64) -> f64 {
    if ratio <= 1e-12 { -120.0 } else { db(ratio) }
}

/// Render one or more cuts as side-by-side polar diagrams (dB scale, 0 dB at the rim, -30 dB at
/// the centre). Plain SVG, no scripts or external resources.
pub fn polar_svg(title: &str, cuts: &[Cut]) -> String {
    let size = 360.0;
    let w = size * cuts.len() as f64;
    let mut s = String::new();
    let _ = writeln!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-label=\"{t}\">",
        h = size + 40.0,
        t = xml(title)
    );
    let _ = writeln!(s, "<title>{}</title>", xml(title));
    let _ = writeln!(s, "<rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>");
    for (i, c) in cuts.iter().enumerate() {
        let (cx, cy, r) = (
            size * i as f64 + size / 2.0,
            size / 2.0 + 30.0,
            size / 2.0 - 30.0,
        );
        let _ = writeln!(
            s,
            "<text x=\"{cx}\" y=\"20\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"14\">{}</text>",
            xml(&c.title)
        );
        for ring in [0.0, -10.0, -20.0, -30.0] {
            let rr = r * (ring + 30.0) / 30.0;
            if rr > 0.0 {
                let _ = writeln!(
                    s,
                    "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{rr:.1}\" fill=\"none\" stroke=\"#bbb\" stroke-width=\"0.7\"/>"
                );
            }
        }
        let _ = writeln!(
            s,
            "<line x1=\"{x0}\" y1=\"{cy}\" x2=\"{x1}\" y2=\"{cy}\" stroke=\"#bbb\" stroke-width=\"0.7\"/><line x1=\"{cx}\" y1=\"{y0}\" x2=\"{cx}\" y2=\"{y1}\" stroke=\"#bbb\" stroke-width=\"0.7\"/>",
            x0 = cx - r,
            x1 = cx + r,
            y0 = cy - r,
            y1 = cy + r
        );
        let pts: Vec<String> =
            c.db.iter()
                .enumerate()
                .map(|(a, &d)| {
                    let rad = r * ((d.max(-30.0) + 30.0) / 30.0);
                    let ang = (a as f64).to_radians();
                    format!("{:.1},{:.1}", cx + rad * ang.cos(), cy - rad * ang.sin())
                })
                .collect();
        let _ = writeln!(
            s,
            "<polygon points=\"{}\" fill=\"#2a6fd6\" fill-opacity=\"0.25\" stroke=\"#1a4fa0\" stroke-width=\"1.5\"/>",
            pts.join(" ")
        );
        let _ = writeln!(
            s,
            "<text x=\"{cx}\" y=\"{y}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"11\">0 dB rim, -10 dB steps, 0 deg = +x</text>",
            y = size + 34.0
        );
    }
    s.push_str("</svg>\n");
    s
}

fn xml(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Everything the CLI prints for one example.
pub struct Report {
    pub text: String,
    pub svg: String,
}

/// Build the report for `name` (one of [`EXAMPLES`]) at `freq_mhz`.
pub fn report(name: &str, freq_mhz: f64) -> Option<Report> {
    let lambda = wavelength_m(freq_mhz);
    let mut text = String::new();
    let array: Array;
    match name {
        "dipole" => {
            array = Array::parasitic(vec![Element::new(0.47, 0.001, 0.0)])?;
            let _ = writeln!(text, "Dipole at {freq_mhz} MHz, wavelength {lambda:.3} m");
            let _ = writeln!(
                text,
                "element length 0.47 lambda = {:.3} m (radius 0.001 lambda)",
                0.47 * lambda
            );
        }
        "yagi3" => {
            array = yagi3_example(0.002);
            let _ = writeln!(
                text,
                "Three-element Yagi at {freq_mhz} MHz, wavelength {lambda:.3} m"
            );
            for (n, e) in ["driven", "reflector", "director"]
                .iter()
                .zip(&array.elements)
            {
                let _ = writeln!(
                    text,
                    "{n:<9} length {:.3} m, position {:+.3} m",
                    e.length * lambda,
                    e.pos[0] * lambda
                );
            }
            let _ = writeln!(text, "(illustrative lengths and spacings, not optimised)");
        }
        "jpole" => {
            let j = jpole_dimensions(freq_mhz, 0.95);
            // Radiation: the half-wave radiator carries the pattern; the stub is a balanced line.
            array = Array {
                elements: vec![Element::new(0.5, 0.001, 0.0)],
                currents: vec![C64::ONE],
            };
            let _ = writeln!(text, "J-pole at {freq_mhz} MHz, velocity factor 0.95");
            let _ = writeln!(
                text,
                "radiator {:.3} m, stub {:.3} m, total {:.3} m",
                j.radiator_m, j.stub_m, j.total_m
            );
            let _ = writeln!(
                text,
                "Pattern below = half-wave dipole approximation (stub assumed non-radiating); feed-point position and impedance are not modelled."
            );
        }
        _ => return None,
    }
    let (dmax, theta, phi) = array.max_directivity();
    let _ = writeln!(
        text,
        "max directivity {:.2} dBi at theta {:.0} deg, phi {:.0} deg (lossless, free space)",
        db(dmax),
        theta.to_degrees(),
        phi.to_degrees()
    );
    if name != "jpole" {
        let z = array.input_impedance();
        let _ = writeln!(text, "input impedance {:.1} {:+.1}j ohm", z.re, z.im);
        let fb = array.intensity(PI / 2.0, 0.0) / array.intensity(PI / 2.0, PI);
        let _ = writeln!(text, "front-to-back (x axis) {:.1} dB", db(fb));
    }
    let cuts = [cut(&array, Plane::E), cut(&array, Plane::H)];
    let svg = polar_svg(&format!("{name} radiation pattern"), &cuts);
    Some(Report { text, svg })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpole_lengths() {
        let j = jpole_dimensions(144.0, 1.0);
        let lambda = wavelength_m(144.0);
        assert!((j.radiator_m - lambda / 2.0).abs() < 1e-12);
        assert!((j.stub_m - lambda / 4.0).abs() < 1e-12);
        assert!((j.total_m - 0.75 * lambda).abs() < 1e-12);
        assert!((j.radiator_m + j.stub_m - j.total_m).abs() < 1e-12);
    }

    #[test]
    fn dipole_cuts_have_the_expected_shape() {
        let a = Array {
            elements: vec![Element::new(0.5, 1e-4, 0.0)],
            currents: vec![C64::ONE],
        };
        let h = cut(&a, Plane::H);
        // H plane of a z-directed dipole is a circle at the maximum.
        assert!(h.db.iter().all(|d| d.abs() < 1e-9));
        let e = cut(&a, Plane::E);
        assert!(e.db[0].abs() < 1e-9, "broadside (+x) is the maximum");
        assert!(e.db[90] < -60.0, "null along the element axis");
        assert!((e.db[0] - e.db[180]).abs() < 1e-9);
        // -3 dB at about 39 degrees from broadside.
        assert!((e.db[39] + 3.0).abs() < 0.3, "{}", e.db[39]);
    }

    #[test]
    fn reports_and_svg() {
        for n in EXAMPLES {
            let r = report(n, 144.0).unwrap();
            assert!(r.text.contains("max directivity"));
            assert!(r.svg.starts_with("<svg") && r.svg.trim_end().ends_with("</svg>"));
            assert!(!r.svg.contains("<script"));
        }
        assert!(report("nope", 144.0).is_none());
        let y = report("yagi3", 144.0).unwrap();
        assert!(y.text.contains("front-to-back"));
    }
}
