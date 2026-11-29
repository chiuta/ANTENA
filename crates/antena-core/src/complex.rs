//! Minimal complex arithmetic and a dense complex linear solver (no dependencies).

use std::ops::{Add, Div, Mul, Neg, Sub};

/// A complex number `re + j*im`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}

impl C64 {
    pub const ZERO: C64 = C64 { re: 0.0, im: 0.0 };
    pub const ONE: C64 = C64 { re: 1.0, im: 0.0 };

    pub const fn new(re: f64, im: f64) -> C64 {
        C64 { re, im }
    }

    /// `e^{j*phase}`.
    pub fn cis(phase: f64) -> C64 {
        C64::new(phase.cos(), phase.sin())
    }

    pub fn conj(self) -> C64 {
        C64::new(self.re, -self.im)
    }

    pub fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    pub fn scale(self, k: f64) -> C64 {
        C64::new(self.re * k, self.im * k)
    }
}

impl Add for C64 {
    type Output = C64;
    fn add(self, o: C64) -> C64 {
        C64::new(self.re + o.re, self.im + o.im)
    }
}

impl Sub for C64 {
    type Output = C64;
    fn sub(self, o: C64) -> C64 {
        C64::new(self.re - o.re, self.im - o.im)
    }
}

impl Mul for C64 {
    type Output = C64;
    fn mul(self, o: C64) -> C64 {
        C64::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}

impl Div for C64 {
    type Output = C64;
    fn div(self, o: C64) -> C64 {
        let d = o.norm_sqr();
        let n = self * o.conj();
        C64::new(n.re / d, n.im / d)
    }
}

impl Neg for C64 {
    type Output = C64;
    fn neg(self) -> C64 {
        C64::new(-self.re, -self.im)
    }
}

/// Solve `A x = b` by Gaussian elimination with partial pivoting.
/// Returns `None` when the matrix is (numerically) singular.
pub fn solve(mut a: Vec<Vec<C64>>, mut b: Vec<C64>) -> Option<Vec<C64>> {
    let n = b.len();
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| {
            a[i][col]
                .abs()
                .partial_cmp(&a[j][col].abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if a[piv][col].abs() < 1e-14 {
            return None;
        }
        a.swap(col, piv);
        b.swap(col, piv);
        for row in col + 1..n {
            let f = a[row][col] / a[col][col];
            let pivot_row = a[col].clone();
            for (dst, src) in a[row][col..].iter_mut().zip(&pivot_row[col..]) {
                *dst = *dst - *src * f;
            }
            let t = b[col] * f;
            b[row] = b[row] - t;
        }
    }
    let mut x = vec![C64::ZERO; n];
    for i in (0..n).rev() {
        let mut s = b[i];
        for k in i + 1..n {
            s = s - a[i][k] * x[k];
        }
        x[i] = s / a[i][i];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: C64, b: C64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn arithmetic() {
        let a = C64::new(1.0, 2.0);
        let b = C64::new(3.0, -1.0);
        assert!(close(a * b, C64::new(5.0, 5.0)));
        assert!(close(a / b, C64::new(0.1, 0.7)));
        assert!(close(C64::cis(std::f64::consts::PI), C64::new(-1.0, 0.0)));
    }

    #[test]
    fn solves_known_3x3() {
        // Built from x = (1+j, 2, -j): b = A x computed by hand.
        let a = vec![
            vec![C64::new(2.0, 0.0), C64::new(0.0, 1.0), C64::new(1.0, 0.0)],
            vec![C64::new(1.0, -1.0), C64::new(3.0, 0.0), C64::new(0.0, 2.0)],
            vec![C64::new(0.0, 0.0), C64::new(1.0, 1.0), C64::new(4.0, 0.0)],
        ];
        let x = [C64::new(1.0, 1.0), C64::new(2.0, 0.0), C64::new(0.0, -1.0)];
        // b0 = 2(1+j) + j*2 + (-j) = 2 + 3j
        // b1 = (1-j)(1+j) + 6 + 2j(-j) = 2 + 6 + 2 = 10
        // b2 = (1+j)*2 + 4(-j) = 2 - 2j
        let b = vec![C64::new(2.0, 3.0), C64::new(10.0, 0.0), C64::new(2.0, -2.0)];
        let got = solve(a, b).unwrap();
        for (g, w) in got.iter().zip(x) {
            assert!(close(*g, w), "{g:?} vs {w:?}");
        }
    }

    #[test]
    fn singular_matrix_is_none() {
        let a = vec![vec![C64::ONE, C64::ONE], vec![C64::ONE, C64::ONE]];
        assert!(solve(a, vec![C64::ONE, C64::ONE]).is_none());
    }
}
