use num_complex::Complex;

use crate::compiler::ir::BuiltinFn;
use crate::error::MathError;
use crate::eval::complex;
use crate::eval::numeric::NumericResult;

/// Dispatch a built-in function call on the given arguments.
///
/// What each function does with complex numbers, and why, is documented with
/// references in `docs/complex-numbers.md`.
pub(crate) fn dispatch(
    kind: BuiltinFn,
    args: &[NumericResult],
) -> Result<NumericResult, MathError> {
    Ok(match kind {
        // Single-argument trig
        BuiltinFn::Sin => unary(args, f64::sin, Complex::sin),
        BuiltinFn::Cos => unary(args, f64::cos, Complex::cos),
        BuiltinFn::Tan => unary(args, f64::tan, Complex::tan),
        BuiltinFn::Asin => unary_promote(args, f64::asin, complex::asin),
        BuiltinFn::Acos => unary_promote(args, f64::acos, complex::acos),
        BuiltinFn::Atan => unary(args, f64::atan, Complex::atan),

        // Hyperbolic
        BuiltinFn::Sinh => unary(args, f64::sinh, Complex::sinh),
        BuiltinFn::Cosh => unary(args, f64::cosh, Complex::cosh),
        BuiltinFn::Tanh => unary(args, f64::tanh, Complex::tanh),

        // Exponential / logarithmic
        BuiltinFn::Exp => unary(args, f64::exp, Complex::exp),
        BuiltinFn::Ln => unary_promote(args, f64::ln, Complex::ln),
        BuiltinFn::Log2 => unary_promote(args, f64::log2, |c| c.ln() / 2.0_f64.ln()),
        BuiltinFn::Log10 => unary_promote(args, f64::log10, |c| c.ln() / 10.0_f64.ln()),
        // Argument order is mathlex's: log(argument, base).
        BuiltinFn::Log => log_with_base(args[0], args[1]),

        // Power / root
        BuiltinFn::Sqrt => {
            let a = args[0];
            a.sqrt()
        }
        BuiltinFn::Cbrt => unary(args, f64::cbrt, |c| c.powf(1.0 / 3.0)),
        BuiltinFn::Abs => {
            let a = args[0];
            match a {
                NumericResult::Real(r) => NumericResult::Real(r.abs()),
                NumericResult::Complex(c) => NumericResult::Real(c.norm()),
            }
        }

        // Rounding
        BuiltinFn::Floor => by_component(args, f64::floor),
        BuiltinFn::Ceil => by_component(args, f64::ceil),
        BuiltinFn::Round => by_component(args, f64::round),

        // Binary
        BuiltinFn::Atan2 => atan2(args[0], args[1])?,
        BuiltinFn::Min => ordered(args, "min", f64::min)?,
        BuiltinFn::Max => ordered(args, "max", f64::max)?,
    })
}

/// Expected argument count for each built-in function.
pub(crate) fn arity(kind: BuiltinFn) -> usize {
    match kind {
        BuiltinFn::Sin
        | BuiltinFn::Cos
        | BuiltinFn::Tan
        | BuiltinFn::Asin
        | BuiltinFn::Acos
        | BuiltinFn::Atan
        | BuiltinFn::Sinh
        | BuiltinFn::Cosh
        | BuiltinFn::Tanh
        | BuiltinFn::Exp
        | BuiltinFn::Ln
        | BuiltinFn::Log2
        | BuiltinFn::Log10
        | BuiltinFn::Sqrt
        | BuiltinFn::Cbrt
        | BuiltinFn::Abs
        | BuiltinFn::Floor
        | BuiltinFn::Ceil
        | BuiltinFn::Round => 1,

        BuiltinFn::Atan2 | BuiltinFn::Log | BuiltinFn::Min | BuiltinFn::Max => 2,
    }
}

/// Resolve a call by name and argument count.
///
/// Only `log` depends on the count: `log(x)` is the natural logarithm, as
/// mathlex documents it, and `log(x, b)` is the logarithm of `x` in base `b`.
pub(crate) fn resolve_call(name: &str, arg_count: usize) -> Option<BuiltinFn> {
    match (resolve(name), arg_count) {
        (Some(BuiltinFn::Log), 1) => Some(BuiltinFn::Ln),
        (kind, _) => kind,
    }
}

/// Resolve a function name string to a BuiltinFn enum, if known.
pub(crate) fn resolve(name: &str) -> Option<BuiltinFn> {
    match name {
        "sin" => Some(BuiltinFn::Sin),
        "cos" => Some(BuiltinFn::Cos),
        "tan" => Some(BuiltinFn::Tan),
        "asin" | "arcsin" => Some(BuiltinFn::Asin),
        "acos" | "arccos" => Some(BuiltinFn::Acos),
        "atan" | "arctan" => Some(BuiltinFn::Atan),
        "atan2" => Some(BuiltinFn::Atan2),
        "sinh" => Some(BuiltinFn::Sinh),
        "cosh" => Some(BuiltinFn::Cosh),
        "tanh" => Some(BuiltinFn::Tanh),
        "exp" => Some(BuiltinFn::Exp),
        "ln" => Some(BuiltinFn::Ln),
        // mathlex's text parser writes log2 as lg
        "log2" | "lg" => Some(BuiltinFn::Log2),
        "log10" => Some(BuiltinFn::Log10),
        "log" => Some(BuiltinFn::Log),
        "sqrt" => Some(BuiltinFn::Sqrt),
        "cbrt" => Some(BuiltinFn::Cbrt),
        "abs" => Some(BuiltinFn::Abs),
        "floor" => Some(BuiltinFn::Floor),
        "ceil" => Some(BuiltinFn::Ceil),
        "round" => Some(BuiltinFn::Round),
        "min" => Some(BuiltinFn::Min),
        "max" => Some(BuiltinFn::Max),
        _ => None,
    }
}

fn unary(
    args: &[NumericResult],
    real_fn: fn(f64) -> f64,
    complex_fn: fn(Complex<f64>) -> Complex<f64>,
) -> NumericResult {
    match args[0] {
        NumericResult::Real(r) => NumericResult::Real(real_fn(r)),
        NumericResult::Complex(c) => NumericResult::Complex(complex_fn(c)).simplify(),
    }
}

/// For functions where real input might produce complex output (e.g., asin(2), ln(-1)).
fn unary_promote(
    args: &[NumericResult],
    real_fn: fn(f64) -> f64,
    complex_fn: fn(Complex<f64>) -> Complex<f64>,
) -> NumericResult {
    match args[0] {
        NumericResult::Real(r) => {
            let result = real_fn(r);
            if result.is_nan() {
                // Try complex path
                let c = complex_fn(Complex::new(r, 0.0));
                NumericResult::Complex(c).simplify()
            } else {
                NumericResult::Real(result)
            }
        }
        NumericResult::Complex(c) => NumericResult::Complex(complex_fn(c)).simplify(),
    }
}

/// Round the real and the imaginary part separately.
fn by_component(args: &[NumericResult], f: fn(f64) -> f64) -> NumericResult {
    match args[0] {
        NumericResult::Real(r) => NumericResult::Real(f(r)),
        NumericResult::Complex(c) => {
            NumericResult::Complex(Complex::new(f(c.re), f(c.im))).simplify()
        }
    }
}

/// Four-quadrant arc tangent of `y / x`.
///
/// Complex arguments use the analytic extension
/// `-i * ln((x + i*y) / sqrt(x^2 + y^2))`, which has no value where
/// `x^2 + y^2 = 0`.
fn atan2(y: NumericResult, x: NumericResult) -> Result<NumericResult, MathError> {
    if let (Some(y), Some(x)) = (y.as_real(), x.as_real()) {
        return Ok(NumericResult::Real(y.atan2(x)));
    }
    let (y, x) = (y.to_complex(), x.to_complex());
    let i = Complex::<f64>::i();
    // Factored form of x^2 + y^2: exactly zero at both singular points
    let square = (x + i * y) * (x - i * y);
    if square == Complex::new(0.0, 0.0) {
        return Err(MathError::SingularPoint { function: "atan2" });
    }
    Ok(NumericResult::Complex(-i * complex::div(x + i * y, complex::sqrt(square)).ln()).simplify())
}

/// A function that compares its two arguments. Complex numbers have no order.
///
/// The result is NaN when either argument is: `f64::min` and `f64::max` would
/// return the other one and hide the undefined value.
fn ordered(
    args: &[NumericResult],
    operation: &'static str,
    f: fn(f64, f64) -> f64,
) -> Result<NumericResult, MathError> {
    match (args[0].as_real(), args[1].as_real()) {
        (Some(a), Some(b)) if a.is_nan() || b.is_nan() => Ok(NumericResult::Real(f64::NAN)),
        (Some(a), Some(b)) => Ok(NumericResult::Real(f(a, b))),
        _ => Err(MathError::ComplexNotSupported { operation }),
    }
}

/// Logarithm of `val` in base `base`.
///
/// A negative real operand has a complex logarithm, so it is promoted, as `ln`
/// does. Other real cases stay real, including the undefined `log(1, 1)`.
fn log_with_base(val: NumericResult, base: NumericResult) -> NumericResult {
    match (val, base) {
        (NumericResult::Real(v), NumericResult::Real(b)) if !(v < 0.0 || b < 0.0) => {
            NumericResult::Real(v.log(b))
        }
        (v, b) => NumericResult::Complex(complex::div(v.to_complex().ln(), b.to_complex().ln()))
            .simplify(),
    }
}

trait Simplify {
    fn simplify(self) -> NumericResult;
}

impl Simplify for NumericResult {
    fn simplify(self) -> NumericResult {
        if let NumericResult::Complex(c) = self {
            if c.im.abs() < 1e-15 {
                return NumericResult::Real(c.re);
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use std::f64::consts::{E, FRAC_PI_2, PI};

    /// Shadows the function under test for the many cases that must succeed.
    fn dispatch(kind: BuiltinFn, args: &[NumericResult]) -> NumericResult {
        super::dispatch(kind, args).unwrap()
    }

    fn real(v: f64) -> NumericResult {
        NumericResult::Real(v)
    }

    fn complex(re: f64, im: f64) -> NumericResult {
        NumericResult::Complex(Complex::new(re, im))
    }

    #[test]
    fn sin_pi_half() {
        let r = dispatch(BuiltinFn::Sin, &[real(FRAC_PI_2)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 1.0, epsilon = 1e-15);
    }

    #[test]
    fn cos_zero() {
        let r = dispatch(BuiltinFn::Cos, &[real(0.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 1.0, epsilon = 1e-15);
    }

    #[test]
    fn tan_zero() {
        let r = dispatch(BuiltinFn::Tan, &[real(0.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 0.0, epsilon = 1e-15);
    }

    #[test]
    fn exp_zero() {
        let r = dispatch(BuiltinFn::Exp, &[real(0.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 1.0, epsilon = 1e-15);
    }

    #[test]
    fn exp_one() {
        let r = dispatch(BuiltinFn::Exp, &[real(1.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), E, epsilon = 1e-15);
    }

    #[test]
    fn ln_e() {
        let r = dispatch(BuiltinFn::Ln, &[real(E)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 1.0, epsilon = 1e-15);
    }

    #[test]
    fn ln_negative_promotes_complex() {
        let r = dispatch(BuiltinFn::Ln, &[real(-1.0)]);
        assert!(r.is_complex());
        let c = r.to_complex();
        assert_abs_diff_eq!(c.re, 0.0, epsilon = 1e-15);
        assert_abs_diff_eq!(c.im, PI, epsilon = 1e-15);
    }

    #[test]
    fn sqrt_four() {
        let r = dispatch(BuiltinFn::Sqrt, &[real(4.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 2.0, epsilon = 1e-15);
    }

    #[test]
    fn sqrt_negative_promotes() {
        let r = dispatch(BuiltinFn::Sqrt, &[real(-4.0)]);
        assert!(r.is_complex());
    }

    #[test]
    fn abs_negative() {
        let r = dispatch(BuiltinFn::Abs, &[real(-5.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 5.0, epsilon = 1e-15);
    }

    #[test]
    fn abs_complex() {
        let r = dispatch(BuiltinFn::Abs, &[complex(3.0, 4.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 5.0, epsilon = 1e-15);
    }

    #[test]
    fn floor_positive() {
        let r = dispatch(BuiltinFn::Floor, &[real(3.7)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 3.0, epsilon = 1e-15);
    }

    #[test]
    fn ceil_positive() {
        let r = dispatch(BuiltinFn::Ceil, &[real(3.2)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 4.0, epsilon = 1e-15);
    }

    #[test]
    fn round_half() {
        let r = dispatch(BuiltinFn::Round, &[real(2.5)]);
        // Rust rounds half to even: 2.5 -> 2.0 (banker's rounding? no, Rust uses round-half-away-from-zero actually)
        // f64::round(2.5) = 3.0
        assert_abs_diff_eq!(r.to_f64().unwrap(), 3.0, epsilon = 1e-15);
    }

    #[test]
    fn atan2_basic() {
        let r = dispatch(BuiltinFn::Atan2, &[real(1.0), real(1.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), PI / 4.0, epsilon = 1e-15);
    }

    #[test]
    fn min_two() {
        let r = dispatch(BuiltinFn::Min, &[real(3.0), real(5.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 3.0, epsilon = 1e-15);
    }

    #[test]
    fn max_two() {
        let r = dispatch(BuiltinFn::Max, &[real(3.0), real(5.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 5.0, epsilon = 1e-15);
    }

    #[test]
    fn log_base_10() {
        let r = dispatch(BuiltinFn::Log, &[real(100.0), real(10.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 2.0, epsilon = 1e-12);
    }

    #[test]
    fn log_complex_argument_real_base() {
        // log_10(i) = ln(i) / ln(10) = i * (pi/2) / ln(10)
        let r = dispatch(BuiltinFn::Log, &[complex(0.0, 1.0), real(10.0)]);
        let c = r.to_complex();
        assert_abs_diff_eq!(c.re, 0.0, epsilon = 1e-15);
        assert_abs_diff_eq!(c.im, PI / 2.0 / 10.0_f64.ln(), epsilon = 1e-15);
    }

    #[test]
    fn log_negative_argument_promotes_to_complex() {
        // log_2(-8) = (ln 8 + i*pi) / ln 2
        let c = dispatch(BuiltinFn::Log, &[real(-8.0), real(2.0)]).to_complex();
        assert_abs_diff_eq!(c.re, 3.0, epsilon = 1e-12);
        assert_abs_diff_eq!(c.im, PI / 2.0_f64.ln(), epsilon = 1e-12);
    }

    #[test]
    fn log_negative_base_promotes_to_complex() {
        // log_{-2}(8) * ln(-2) = ln 8
        let c = dispatch(BuiltinFn::Log, &[real(8.0), real(-2.0)]).to_complex();
        let back = c * Complex::new(-2.0, 0.0).ln();
        assert_abs_diff_eq!(back.re, 8.0_f64.ln(), epsilon = 1e-12);
        assert_abs_diff_eq!(back.im, 0.0, epsilon = 1e-12);
    }

    #[test]
    fn log_undefined_real_case_stays_real() {
        let r = dispatch(BuiltinFn::Log, &[real(1.0), real(1.0)]);
        assert!(matches!(r, NumericResult::Real(v) if v.is_nan()));
    }

    #[test]
    fn log2_eight() {
        let r = dispatch(BuiltinFn::Log2, &[real(8.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 3.0, epsilon = 1e-15);
    }

    #[test]
    fn log10_thousand() {
        let r = dispatch(BuiltinFn::Log10, &[real(1000.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 3.0, epsilon = 1e-15);
    }

    #[test]
    fn cbrt_eight() {
        let r = dispatch(BuiltinFn::Cbrt, &[real(8.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 2.0, epsilon = 1e-15);
    }

    #[test]
    fn sinh_zero() {
        let r = dispatch(BuiltinFn::Sinh, &[real(0.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 0.0, epsilon = 1e-15);
    }

    #[test]
    fn cosh_zero() {
        let r = dispatch(BuiltinFn::Cosh, &[real(0.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 1.0, epsilon = 1e-15);
    }

    #[test]
    fn tanh_zero() {
        let r = dispatch(BuiltinFn::Tanh, &[real(0.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 0.0, epsilon = 1e-15);
    }

    #[test]
    fn asin_one() {
        let r = dispatch(BuiltinFn::Asin, &[real(1.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), FRAC_PI_2, epsilon = 1e-15);
    }

    #[test]
    fn asin_two_promotes_complex() {
        let r = dispatch(BuiltinFn::Asin, &[real(2.0)]);
        assert!(r.is_complex());
    }

    #[test]
    fn acos_one() {
        let r = dispatch(BuiltinFn::Acos, &[real(1.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), 0.0, epsilon = 1e-15);
    }

    #[test]
    fn atan_one() {
        let r = dispatch(BuiltinFn::Atan, &[real(1.0)]);
        assert_abs_diff_eq!(r.to_f64().unwrap(), PI / 4.0, epsilon = 1e-15);
    }

    #[test]
    fn sin_complex() {
        let r = dispatch(BuiltinFn::Sin, &[complex(0.0, 1.0)]);
        // sin(i) = i*sinh(1)
        assert!(r.is_complex());
    }

    #[test]
    fn resolve_known_functions() {
        assert_eq!(resolve("sin"), Some(BuiltinFn::Sin));
        assert_eq!(resolve("arcsin"), Some(BuiltinFn::Asin));
        assert_eq!(resolve("arccos"), Some(BuiltinFn::Acos));
        assert_eq!(resolve("arctan"), Some(BuiltinFn::Atan));
        assert_eq!(resolve("log"), Some(BuiltinFn::Log));
    }

    #[test]
    fn resolve_unknown() {
        assert_eq!(resolve("foobar"), None);
    }

    #[test]
    fn arity_unary_functions() {
        assert_eq!(arity(BuiltinFn::Sin), 1);
        assert_eq!(arity(BuiltinFn::Sqrt), 1);
        assert_eq!(arity(BuiltinFn::Abs), 1);
    }

    #[test]
    fn arity_binary_functions() {
        assert_eq!(arity(BuiltinFn::Atan2), 2);
        assert_eq!(arity(BuiltinFn::Log), 2);
        assert_eq!(arity(BuiltinFn::Min), 2);
        assert_eq!(arity(BuiltinFn::Max), 2);
    }

    #[test]
    fn rounding_complex_works_by_component() {
        // Same values as Julia 1.13, SymPy 1.14 and mpmath 1.3
        let z = complex(2.7, -1.5);
        assert_eq!(dispatch(BuiltinFn::Floor, &[z]), complex(2.0, -2.0));
        assert_eq!(dispatch(BuiltinFn::Ceil, &[z]), complex(3.0, -1.0));
        assert_eq!(dispatch(BuiltinFn::Round, &[z]), complex(3.0, -2.0));
    }

    #[test]
    fn atan2_complex_uses_the_analytic_extension() {
        // SymPy 1.14: N(atan2(2.7 - 1.5*I, 1 + 5*I))
        let c = dispatch(BuiltinFn::Atan2, &[complex(2.7, -1.5), complex(1.0, 5.0)]).to_complex();
        assert_abs_diff_eq!(c.re, -0.263999448450181, epsilon = 1e-14);
        assert_abs_diff_eq!(c.im, -0.617666535627869, epsilon = 1e-14);
    }

    #[test]
    fn atan2_extension_meets_the_real_function_in_every_quadrant() {
        for (y, x) in [(1.0, 2.0), (1.0, -2.0), (-1.0, -2.0), (-1.0, 2.0)] {
            let c = dispatch(BuiltinFn::Atan2, &[complex(y, 1e-13), real(x)]).to_complex();
            assert_abs_diff_eq!(c.re, f64::atan2(y, x), epsilon = 1e-12);
        }
    }

    #[test]
    fn atan2_singular_points_are_errors() {
        for y in [complex(0.0, 2.0), complex(0.0, -2.0)] {
            assert_eq!(
                super::dispatch(BuiltinFn::Atan2, &[y, real(2.0)]),
                Err(MathError::SingularPoint { function: "atan2" })
            );
        }
    }

    #[test]
    fn min_and_max_return_nan_when_either_argument_is_nan() {
        for kind in [BuiltinFn::Min, BuiltinFn::Max] {
            for other in [7.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                for args in [[f64::NAN, other], [other, f64::NAN]] {
                    let r = dispatch(kind, &args.map(real)).to_f64().unwrap();
                    assert!(r.is_nan(), "{kind:?}{args:?} = {r}");
                }
            }
        }
    }

    #[test]
    fn min_and_max_reject_complex_numbers() {
        for (kind, operation) in [(BuiltinFn::Min, "min"), (BuiltinFn::Max, "max")] {
            assert_eq!(
                super::dispatch(kind, &[complex(1.0, 5.0), real(2.0)]),
                Err(MathError::ComplexNotSupported { operation })
            );
        }
    }

    #[test]
    fn complex_type_with_zero_imaginary_part_counts_as_real() {
        assert_eq!(
            dispatch(BuiltinFn::Max, &[complex(3.0, 0.0), real(2.0)]),
            real(3.0)
        );
    }
}
