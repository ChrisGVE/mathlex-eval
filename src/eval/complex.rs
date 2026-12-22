//! Complex operations that `num-complex` computes with avoidable error.
//!
//! `num-complex` 0.4 divides by `c^2 + d^2`, which overflows; takes `sqrt` in
//! polar form, which loses the small part next to the negative real axis; and
//! computes `asin` and `acos` as a logarithm of two terms that cancel. The
//! methods here avoid all three. Everything else stays with `num-complex`.

use num_complex::Complex;

/// Above this, `asin` and `acos` use their limit for large arguments, because
/// `asinh` doubles its argument and would overflow.
const LARGE: f64 = f64::MAX / 8.0;

/// `numerator / denominator`, without overflow or underflow on the way.
///
/// Both operands are first scaled by a power of two to a size near 1, as
/// C99 (Annex G.5.1) does for the denominator. The caller has excluded a zero
/// denominator.
pub(crate) fn div(numerator: Complex<f64>, denominator: Complex<f64>) -> Complex<f64> {
    if denominator.im == 0.0 {
        return Complex::new(numerator.re / denominator.re, numerator.im / denominator.re);
    }
    if denominator.re == 0.0 {
        return Complex::new(
            numerator.im / denominator.im,
            -numerator.re / denominator.im,
        );
    }
    if is_infinite(denominator) && numerator.is_finite() {
        return Complex::new(0.0, 0.0);
    }
    let (n, n_exponent) = normalise(numerator);
    let (d, d_exponent) = normalise(denominator);
    let square = d.re * d.re + d.im * d.im;
    let exponent = n_exponent - d_exponent;
    Complex::new(
        scale((n.re * d.re + n.im * d.im) / square, exponent),
        scale((n.im * d.re - n.re * d.im) / square, exponent),
    )
}

/// Principal square root; the sign of `z.im`, zero included, picks the side of
/// the branch cut.
///
/// The larger part is computed first and the other one by division, so that
/// neither comes from a subtraction.
pub(crate) fn sqrt(z: Complex<f64>) -> Complex<f64> {
    if z.re == 0.0 && z.im == 0.0 {
        return Complex::new(0.0, z.im);
    }
    if z.im.is_infinite() {
        return Complex::new(f64::INFINITY, z.im);
    }
    // An even exponent keeps the scaling exact after the square root
    let (_, exponent) = normalise(z);
    let half = exponent.div_euclid(2);
    let (re, im) = (scale(z.re, -2 * half), scale(z.im, -2 * half));
    let larger = scale(((re.abs() + re.hypot(im)) / 2.0).sqrt(), half);
    // From the unscaled part: scaling can push a small one out of range
    let smaller = z.im.abs() / (2.0 * larger);
    if z.re >= 0.0 {
        Complex::new(larger, smaller.copysign(z.im))
    } else {
        Complex::new(smaller, larger.copysign(z.im))
    }
}

/// Principal inverse sine, by Kahan's formula ("Branch cuts for complex
/// elementary functions", 1987).
pub(crate) fn asin(z: Complex<f64>) -> Complex<f64> {
    let z = on_cut(z);
    if is_large(z) {
        return Complex::new(z.re.atan2(z.im.abs()), ln_twice_norm(z).copysign(z.im));
    }
    let (minus, plus) = roots_around_one(z);
    Complex::new(
        z.re.atan2(minus.re * plus.re - minus.im * plus.im),
        (minus.re * plus.im - minus.im * plus.re).asinh(),
    )
}

/// Principal inverse cosine, by Kahan's formula (see [`asin`]).
pub(crate) fn acos(z: Complex<f64>) -> Complex<f64> {
    let z = on_cut(z);
    if is_large(z) {
        return Complex::new(z.im.abs().atan2(z.re), ln_twice_norm(z).copysign(-z.im));
    }
    let (minus, plus) = roots_around_one(z);
    Complex::new(
        2.0 * minus.re.atan2(plus.re),
        (plus.re * minus.im - plus.im * minus.re).asinh(),
    )
}

/// Choose the side of the cut for a point on the real axis.
///
/// The sign of a zero imaginary part is ignored: the cut above 1 belongs to
/// the lower half plane and the cut below -1 to the upper one.
fn on_cut(z: Complex<f64>) -> Complex<f64> {
    if z.im == 0.0 {
        Complex::new(z.re, if z.re > 0.0 { -0.0 } else { 0.0 })
    } else {
        z
    }
}

/// `sqrt(1 - z)` and `sqrt(1 + z)`.
fn roots_around_one(z: Complex<f64>) -> (Complex<f64>, Complex<f64>) {
    (
        sqrt(Complex::new(1.0 - z.re, -z.im)),
        sqrt(Complex::new(1.0 + z.re, z.im)),
    )
}

fn is_large(z: Complex<f64>) -> bool {
    z.re.abs() > LARGE || z.im.abs() > LARGE
}

/// `ln(2 |z|)`, without overflow.
fn ln_twice_norm(z: Complex<f64>) -> f64 {
    (z.re / 4.0).hypot(z.im / 4.0).ln() + 3.0 * std::f64::consts::LN_2
}

fn is_infinite(z: Complex<f64>) -> bool {
    z.re.is_infinite() || z.im.is_infinite()
}

/// Split `z` into a number whose larger part is close to 1 and a power of two.
///
/// Zero, infinite and NaN values are returned as they are, with exponent 0.
fn normalise(z: Complex<f64>) -> (Complex<f64>, i32) {
    let size = z.re.abs().max(z.im.abs());
    if size == 0.0 || !z.is_finite() {
        return (z, 0);
    }
    let exponent = size.log2().floor() as i32;
    (
        Complex::new(scale(z.re, -exponent), scale(z.im, -exponent)),
        exponent,
    )
}

/// `x * 2^exponent`. In two steps, since `2^exponent` alone may not fit an `f64`.
fn scale(x: f64, exponent: i32) -> f64 {
    let first = exponent / 2;
    x * 2f64.powi(first) * 2f64.powi(exponent - first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6};

    /// `(re, im)` of the argument and of the exact result, rounded to `f64`.
    /// Computed with mpmath at 60 digits.
    type Case = (f64, f64, f64, f64);

    fn assert_close(actual: f64, expected: f64, context: &str) {
        let tolerance = 4.0 * f64::EPSILON * expected.abs();
        assert!(
            actual == expected || (actual - expected).abs() <= tolerance,
            "{context}: got {actual:e}, expected {expected:e}"
        );
    }

    fn check(name: &str, f: fn(Complex<f64>) -> Complex<f64>, cases: &[Case]) {
        for &(re, im, expected_re, expected_im) in cases {
            let result = f(Complex::new(re, im));
            assert_close(
                result.re,
                expected_re,
                &format!("{name}({re:e}, {im:e}).re"),
            );
            assert_close(
                result.im,
                expected_im,
                &format!("{name}({re:e}, {im:e}).im"),
            );
        }
    }

    #[test]
    fn sqrt_matches_reference() {
        check(
            "sqrt",
            sqrt,
            &[
                (-1.0, -1e-14, 5e-15, -1.0),
                (-1.0, 1e-14, 5e-15, 1.0),
                (-4.0, 1e-300, 2.5e-301, 2.0),
                (3.0, 4.0, 2.0, 1.0),
                (-3.0, 4.0, 1.0, 2.0),
                (3.0, -4.0, 2.0, -1.0),
                (1e300, 1e300, 1.09868411346781e150, 4.550898605622274e149),
                (-1e300, 1e-10, 5e-161, 1e150),
                (
                    1e-310,
                    1e-310,
                    1.0986841134678082e-155,
                    4.5508986056222663e-156,
                ),
                (0.0, 2.0, 1.0, 1.0),
                (
                    0.0,
                    -1e-200,
                    7.071067811865475e-101,
                    -7.071067811865475e-101,
                ),
                (5e-324, 0.0, 2.2227587494850775e-162, 0.0),
            ],
        );
    }

    #[test]
    fn sqrt_follows_the_sign_of_a_zero_imaginary_part() {
        assert_eq!(sqrt(Complex::new(-1.0, 0.0)), Complex::new(0.0, 1.0));
        assert_eq!(sqrt(Complex::new(-1.0, -0.0)), Complex::new(0.0, -1.0));
    }

    #[test]
    fn sqrt_of_infinite_parts() {
        let inf = f64::INFINITY;
        assert_eq!(sqrt(Complex::new(1.0, -inf)), Complex::new(inf, -inf));
        assert_eq!(sqrt(Complex::new(-inf, 1.0)), Complex::new(0.0, inf));
        assert!(sqrt(Complex::new(f64::NAN, 1.0)).re.is_nan());
    }

    #[test]
    fn asin_matches_reference() {
        check(
            "asin",
            asin,
            &[
                (0.0, 3e7, 0.0, 17.909855120186375),
                (0.0, 1e8, 0.0, 19.11382792451231),
                (0.0, -1e8, 0.0, -19.11382792451231),
                (0.0, 1e200, 0.0, 461.2101657793691),
                (1e200, -1e200, FRAC_PI_4, -461.55673936964905),
                (1e308, 1e308, FRAC_PI_4, 710.235929413006),
                (0.5, 1e-20, FRAC_PI_6, 1.1547005383792515e-20),
                (0.5, 0.25, 0.5016088532755008, 0.2813960562452928),
                (-0.5, 0.25, -0.5016088532755008, 0.2813960562452928),
                (1.0, 1e-18, 1.5707963257948967, 1e-9),
                (3.0, 1e-12, 1.570796326794543, 1.762747174039086),
                (-3.0, -1e-12, -1.570796326794543, -1.762747174039086),
                (1e-200, 1e-200, 1e-200, 1e-200),
                (2.0, -5.0, 0.374670804825527, -2.3830308809003258),
            ],
        );
    }

    #[test]
    fn acos_matches_reference() {
        check(
            "acos",
            acos,
            &[
                (0.0, 3e7, FRAC_PI_2, -17.909855120186375),
                (0.0, 1e8, FRAC_PI_2, -19.11382792451231),
                (0.0, -1e8, FRAC_PI_2, 19.11382792451231),
                (0.0, 1e200, FRAC_PI_2, -461.2101657793691),
                (1e200, -1e200, FRAC_PI_4, 461.55673936964905),
                (1e308, 1e308, FRAC_PI_4, -710.235929413006),
                (0.5, 1e-20, FRAC_PI_3, -1.1547005383792515e-20),
                (0.5, 0.25, 1.0691874735193958, -0.2813960562452928),
                (-0.5, 0.25, 2.0724051800703975, -0.2813960562452928),
                (1.0, 1e-18, 1e-9, -1e-9),
                (3.0, 1e-12, 3.5355339059327374e-13, -1.762747174039086),
                (-3.0, -1e-12, 3.1415926535894396, 1.762747174039086),
                (1e-200, 1e-200, FRAC_PI_2, -1e-200),
                (2.0, -5.0, 1.1961255219693696, 2.3830308809003258),
            ],
        );
    }

    /// The side `num-complex` picked, which mpmath and SymPy also pick.
    #[test]
    fn asin_and_acos_keep_their_side_of_the_cut() {
        let im = 1.3169578969248166;
        for zero in [0.0, -0.0] {
            assert_close(asin(Complex::new(2.0, zero)).im, -im, "asin(2)");
            assert_close(asin(Complex::new(-2.0, zero)).im, im, "asin(-2)");
            assert_close(acos(Complex::new(2.0, zero)).im, im, "acos(2)");
            assert_close(acos(Complex::new(-2.0, zero)).im, -im, "acos(-2)");
        }
    }

    #[test]
    fn div_matches_reference() {
        #[rustfmt::skip]
        let cases = [
            (1.0, 1.0, 1e200, 1e200, 1e-200, 0.0),
            (1e200, 1e200, 1e200, 1e200, 1.0, 0.0),
            (1.0, 2.0, 3.0, 4.0, 0.44, 0.08),
            (1e-200, 1e-200, 1e-200, -1e-200, 0.0, 1.0),
            (1e308, 1e308, 1e308, -1e308, 0.0, 1.0),
            (1.0, 1.0, 1e-310, 1e-310, f64::INFINITY, 0.0),
            (1e-300, 1e300, 1e300, 0.0, 0.0, 1.0),
            (1.0, 1.0, 1e308, 1e-308, 1e-308, 1e-308),
            (3.0, -5.0, 0.0, 2.0, -2.5, -1.5),
            (1e300, 1.0, 1e-5, 1e5, 1.0000000000000001e285, -1.0000000000000001e295),
            (1e-310, 1e-310, 1e-310, 2e-310, 0.6, -0.2),
            (1e154, 1.0, 1e-170, 1e154, 1e-154, -1.0),
        ];
        for (a, b, c, d, re, im) in cases {
            let result = div(Complex::new(a, b), Complex::new(c, d));
            let context = format!("({a:e}, {b:e}) / ({c:e}, {d:e})");
            assert_close(result.re, re, &context);
            assert_close(result.im, im, &context);
        }
    }

    #[test]
    fn div_by_an_infinite_number_is_zero() {
        let inf = f64::INFINITY;
        let result = div(Complex::new(1.0, 2.0), Complex::new(inf, 1.0));
        assert_eq!(result, Complex::new(0.0, 0.0));
    }
}
