use std::collections::HashMap;

use approx::assert_abs_diff_eq;
use mathlex::{BinaryOp, ExprKind, Expression, MathConstant};

use mathlex_eval::{EvalError, EvalInput, NumericResult, compile, eval};

// ---------------------------------------------------------------------------
// AST builder helpers
// ---------------------------------------------------------------------------

fn int(v: i64) -> Expression {
    Expression::integer(v)
}

fn var(name: &str) -> Expression {
    Expression::variable(name)
}

fn binop(op: BinaryOp, left: Expression, right: Expression) -> Expression {
    ExprKind::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
    .into()
}

fn func(name: &str, args: Vec<Expression>) -> Expression {
    ExprKind::Function {
        name: name.into(),
        args,
    }
    .into()
}

fn no_constants() -> HashMap<&'static str, NumericResult> {
    HashMap::new()
}

/// Compile `ast`, evaluate with `args`, and return the scalar result.
fn eval_scalar(
    ast: &Expression,
    args: HashMap<&str, EvalInput>,
) -> Result<NumericResult, EvalError> {
    let compiled = compile(ast, &no_constants()).expect("compile failed");
    let handle = eval(&compiled, args)?;
    handle.scalar()
}

/// Evaluate a no-argument AST directly (compile-time constants only).
fn eval_const(ast: &Expression) -> f64 {
    let compiled = compile(ast, &no_constants()).expect("compile failed");
    let handle = eval(&compiled, HashMap::new()).expect("eval failed");
    handle
        .scalar()
        .expect("scalar failed")
        .to_f64()
        .expect("expected real result")
}

/// Build `args` for a single variable.
fn args1(name: &str, v: f64) -> HashMap<&str, EvalInput> {
    let mut m = HashMap::new();
    m.insert(name, EvalInput::Scalar(v));
    m
}

/// Build `args` for two variables.
fn args2<'a>(n1: &'a str, v1: f64, n2: &'a str, v2: f64) -> HashMap<&'a str, EvalInput> {
    let mut m = HashMap::new();
    m.insert(n1, EvalInput::Scalar(v1));
    m.insert(n2, EvalInput::Scalar(v2));
    m
}

// ---------------------------------------------------------------------------
// 1. Arithmetic: add, sub, mul, div, pow, mod
// ---------------------------------------------------------------------------

#[test]
fn arithmetic_add() {
    // x + y with x=3, y=4 → 7
    let ast = binop(BinaryOp::Add, var("x"), var("y"));
    let result = eval_scalar(&ast, args2("x", 3.0, "y", 4.0)).unwrap();
    assert_abs_diff_eq!(result.to_f64().unwrap(), 7.0, epsilon = 1e-10);
}

#[test]
fn arithmetic_sub() {
    // x - y with x=10, y=3 → 7
    let ast = binop(BinaryOp::Sub, var("x"), var("y"));
    let result = eval_scalar(&ast, args2("x", 10.0, "y", 3.0)).unwrap();
    assert_abs_diff_eq!(result.to_f64().unwrap(), 7.0, epsilon = 1e-10);
}

#[test]
fn arithmetic_mul() {
    // x * y with x=6, y=7 → 42
    let ast = binop(BinaryOp::Mul, var("x"), var("y"));
    let result = eval_scalar(&ast, args2("x", 6.0, "y", 7.0)).unwrap();
    assert_abs_diff_eq!(result.to_f64().unwrap(), 42.0, epsilon = 1e-10);
}

#[test]
fn arithmetic_div() {
    // x / y with x=15, y=4 → 3.75
    let ast = binop(BinaryOp::Div, var("x"), var("y"));
    let result = eval_scalar(&ast, args2("x", 15.0, "y", 4.0)).unwrap();
    assert_abs_diff_eq!(result.to_f64().unwrap(), 3.75, epsilon = 1e-10);
}

#[test]
fn arithmetic_pow() {
    // x ^ y with x=2, y=10 → 1024
    let ast = binop(BinaryOp::Pow, var("x"), var("y"));
    let result = eval_scalar(&ast, args2("x", 2.0, "y", 10.0)).unwrap();
    assert_abs_diff_eq!(result.to_f64().unwrap(), 1024.0, epsilon = 1e-10);
}

#[test]
fn arithmetic_mod() {
    // x % y with x=17, y=5 → 2
    let ast = binop(BinaryOp::Mod, var("x"), var("y"));
    let result = eval_scalar(&ast, args2("x", 17.0, "y", 5.0)).unwrap();
    assert_abs_diff_eq!(result.to_f64().unwrap(), 2.0, epsilon = 1e-10);
}

// ---------------------------------------------------------------------------
// 2. Built-in functions against known values
// ---------------------------------------------------------------------------

#[test]
fn builtin_sin_pi_over_2() {
    // sin(π/2) = 1
    let ast = func(
        "sin",
        vec![binop(
            BinaryOp::Div,
            Expression::constant(MathConstant::Pi),
            int(2),
        )],
    );
    assert_abs_diff_eq!(eval_const(&ast), 1.0, epsilon = 1e-10);
}

#[test]
fn builtin_cos_zero() {
    // cos(0) = 1
    let ast = func("cos", vec![int(0)]);
    assert_abs_diff_eq!(eval_const(&ast), 1.0, epsilon = 1e-10);
}

#[test]
fn builtin_exp_zero() {
    // exp(0) = 1
    let ast = func("exp", vec![int(0)]);
    assert_abs_diff_eq!(eval_const(&ast), 1.0, epsilon = 1e-10);
}

#[test]
fn builtin_exp_one() {
    // exp(1) = e
    let ast = func("exp", vec![int(1)]);
    assert_abs_diff_eq!(eval_const(&ast), std::f64::consts::E, epsilon = 1e-10);
}

#[test]
fn builtin_ln_e() {
    // ln(e) = 1
    let ast = func("ln", vec![Expression::constant(MathConstant::E)]);
    assert_abs_diff_eq!(eval_const(&ast), 1.0, epsilon = 1e-10);
}

#[test]
fn builtin_sqrt_four() {
    // sqrt(4) = 2
    let ast = func("sqrt", vec![int(4)]);
    assert_abs_diff_eq!(eval_const(&ast), 2.0, epsilon = 1e-10);
}

#[test]
fn builtin_abs_negative() {
    // abs(-5) = 5
    let ast = func(
        "abs",
        vec![
            ExprKind::Unary {
                op: mathlex::UnaryOp::Neg,
                operand: Box::new(int(5)),
            }
            .into(),
        ],
    );
    assert_abs_diff_eq!(eval_const(&ast), 5.0, epsilon = 1e-10);
}

#[test]
fn builtin_floor() {
    // floor(3.7): build as floor(x) with x = 3.7
    let ast = func("floor", vec![var("x")]);
    let compiled = compile(&ast, &no_constants()).unwrap();
    let handle = eval(&compiled, args1("x", 3.7)).unwrap();
    let result = handle.scalar().unwrap().to_f64().unwrap();
    assert_abs_diff_eq!(result, 3.0, epsilon = 1e-10);
}

#[test]
fn builtin_ceil() {
    // ceil(3.2): build as ceil(x) with x = 3.2
    let ast = func("ceil", vec![var("x")]);
    let compiled = compile(&ast, &no_constants()).unwrap();
    let handle = eval(&compiled, args1("x", 3.2)).unwrap();
    let result = handle.scalar().unwrap().to_f64().unwrap();
    assert_abs_diff_eq!(result, 4.0, epsilon = 1e-10);
}

#[test]
fn builtin_log2_eight() {
    // log2(8) = 3
    let ast = func("log2", vec![int(8)]);
    assert_abs_diff_eq!(eval_const(&ast), 3.0, epsilon = 1e-10);
}

#[test]
fn builtin_log10_thousand() {
    // log10(1000) = 3
    let ast = func("log10", vec![int(1000)]);
    assert_abs_diff_eq!(eval_const(&ast), 3.0, epsilon = 1e-10);
}

// ---------------------------------------------------------------------------
// 3. Rational: 3/4 → 0.75
// ---------------------------------------------------------------------------

#[test]
fn rational_three_quarters() {
    let ast = ExprKind::Rational {
        numerator: Box::new(int(3)),
        denominator: Box::new(int(4)),
    }
    .into();
    assert_abs_diff_eq!(eval_const(&ast), 0.75, epsilon = 1e-15);
}

// ---------------------------------------------------------------------------
// 4. Nested: sin(x^2 + 1) with x=0 → sin(1)
// ---------------------------------------------------------------------------

#[test]
fn nested_sin_x_squared_plus_one() {
    let x_sq = binop(BinaryOp::Pow, var("x"), int(2));
    let inner = binop(BinaryOp::Add, x_sq, int(1));
    let ast = func("sin", vec![inner]);
    let result = eval_scalar(&ast, args1("x", 0.0)).unwrap();
    assert_abs_diff_eq!(result.to_f64().unwrap(), 1.0_f64.sin(), epsilon = 1e-10);
}

// ---------------------------------------------------------------------------
// 5. Sum: Σ_{k=1}^{5} k → 15
// ---------------------------------------------------------------------------

#[test]
fn sum_one_to_five() {
    let ast = ExprKind::Sum {
        index: "k".into(),
        lower: Box::new(int(1)),
        upper: Box::new(int(5)),
        body: Box::new(var("k")),
    }
    .into();
    assert_abs_diff_eq!(eval_const(&ast), 15.0, epsilon = 1e-10);
}

// ---------------------------------------------------------------------------
// 6. Product: Π_{k=1}^{4} k → 24
// ---------------------------------------------------------------------------

#[test]
fn product_one_to_four() {
    let ast = ExprKind::Product {
        index: "k".into(),
        lower: Box::new(int(1)),
        upper: Box::new(int(4)),
        body: Box::new(var("k")),
    }
    .into();
    assert_abs_diff_eq!(eval_const(&ast), 24.0, epsilon = 1e-10);
}

// ---------------------------------------------------------------------------
// 7. Division by zero → EvalError::DivisionByZero
// ---------------------------------------------------------------------------

#[test]
fn division_by_zero_at_eval_time() {
    // x / y compiled with y free; passing y=0 at eval time triggers EvalError
    let ast = binop(BinaryOp::Div, var("x"), var("y"));
    let compiled = compile(&ast, &no_constants()).unwrap();
    let handle = eval(&compiled, args2("x", 5.0, "y", 0.0)).unwrap();
    let err = handle.scalar().unwrap_err();
    assert!(
        matches!(err, EvalError::DivisionByZero),
        "expected DivisionByZero, got {err:?}"
    );
}

// ---------------------------------------------------------------------------
// 8. Unknown argument → EvalError::UnknownArgument
// ---------------------------------------------------------------------------

#[test]
fn unknown_argument_error() {
    // Compile x+1; pass z which is not expected
    let ast = binop(BinaryOp::Add, var("x"), int(1));
    let compiled = compile(&ast, &no_constants()).unwrap();
    let mut extra_args = HashMap::new();
    extra_args.insert("x", EvalInput::Scalar(1.0));
    extra_args.insert("z", EvalInput::Scalar(2.0));
    let err = eval(&compiled, extra_args).unwrap_err();
    assert!(
        matches!(err, EvalError::UnknownArgument { .. }),
        "expected UnknownArgument, got {err:?}"
    );
}

// ---------------------------------------------------------------------------
// 9. Missing argument → EvalError::MissingArgument
// ---------------------------------------------------------------------------

#[test]
fn missing_argument_error() {
    // Compile x + y; provide only x
    let ast = binop(BinaryOp::Add, var("x"), var("y"));
    let compiled = compile(&ast, &no_constants()).unwrap();
    let err = eval(&compiled, args1("x", 1.0)).unwrap_err();
    assert!(
        matches!(err, EvalError::MissingArgument { .. }),
        "expected MissingArgument, got {err:?}"
    );
}

// ---------------------------------------------------------------------------
// Logarithm with an explicit base, as mathlex parses it: log(argument, base)
// ---------------------------------------------------------------------------

fn eval_at(ast: &Expression, x: f64) -> f64 {
    let compiled = compile(ast, &no_constants()).unwrap();
    let args = HashMap::from([("x", EvalInput::Scalar(x))]);
    eval(&compiled, args)
        .unwrap()
        .scalar()
        .unwrap()
        .to_f64()
        .unwrap()
}

#[test]
fn log_with_base_from_latex() {
    let log2 = mathlex::parse_latex(r"\log_{2}(x)").unwrap();
    assert_abs_diff_eq!(eval_at(&log2, 8.0), 3.0, epsilon = 1e-12);

    let log10 = mathlex::parse_latex(r"\log_{10}(x)").unwrap();
    assert_abs_diff_eq!(eval_at(&log10, 1000.0), 3.0, epsilon = 1e-12);
}

#[test]
fn log_with_base_from_text() {
    let ast = mathlex::parse("log(x, 2)").unwrap();
    assert_abs_diff_eq!(eval_at(&ast, 8.0), 3.0, epsilon = 1e-12);
}

#[test]
fn log_with_base_folds_constants_in_the_same_order() {
    let ast = mathlex::parse_latex(r"\log_{2}(8)").unwrap();
    let compiled = compile(&ast, &no_constants()).unwrap();
    let r = eval(&compiled, HashMap::<&str, EvalInput>::new())
        .unwrap()
        .scalar()
        .unwrap();
    assert_abs_diff_eq!(r.to_f64().unwrap(), 3.0, epsilon = 1e-12);
}

#[test]
fn log_with_one_argument_is_natural() {
    for ast in [
        mathlex::parse("log(x)").unwrap(),
        mathlex::parse_latex(r"\log(x)").unwrap(),
    ] {
        assert_abs_diff_eq!(eval_at(&ast, 100.0), 100.0_f64.ln(), epsilon = 1e-15);
    }
}

#[test]
fn log2_from_text_under_both_names() {
    for text in ["log2(x)", "lg(x)"] {
        let ast = mathlex::parse(text).unwrap();
        assert_abs_diff_eq!(eval_at(&ast, 8.0), 3.0, epsilon = 1e-15);
    }
}

#[test]
fn factorial_at_the_limit_of_f64() {
    let ast = mathlex::parse("x!").unwrap();
    assert_abs_diff_eq!(
        eval_at(&ast, 170.0) / 7.257415615307994e306,
        1.0,
        epsilon = 1e-12
    );
    assert_eq!(eval_at(&ast, 171.0), f64::INFINITY);
    // Used to loop once per unit, which took hours
    assert_eq!(eval_at(&ast, 1e15), f64::INFINITY);
}

#[test]
fn min_and_max_do_not_hide_an_undefined_argument() {
    // ln(0) - ln(0) is -inf - -inf, which is NaN.
    let zero = HashMap::from([("x", NumericResult::Real(0.0))]);
    for text in ["max(ln(x) - ln(x), 7)", "min(7, ln(x) - ln(x))"] {
        let ast = mathlex::parse(text).unwrap();

        let compiled = compile(&ast, &HashMap::new()).unwrap();
        let args = HashMap::from([("x", EvalInput::Scalar(0.0))]);
        let evaluated = eval(&compiled, args).unwrap().scalar().unwrap();
        assert!(
            evaluated.to_f64().unwrap().is_nan(),
            "{text}: {evaluated:?}"
        );

        let folded = compile(&ast, &zero).unwrap();
        let folded = eval(&folded, HashMap::new()).unwrap().scalar().unwrap();
        assert!(folded.to_f64().unwrap().is_nan(), "{text}: {folded:?}");
    }
}
