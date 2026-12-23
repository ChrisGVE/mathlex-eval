# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Breaking Changes

- `CompileError` and `EvalError` have three new variants, `ComplexNotSupported`,
  `InvalidFactorial` and `SingularPoint`, and are now `#[non_exhaustive]`. A
  `match` on them needs a catch-all arm. (#5)

### Changed

- `floor`, `ceil` and `round` of a complex number round both parts, and `atan2`
  uses its analytic extension. They silently dropped the imaginary part. See
  `docs/complex-numbers.md` for the practice this follows. (#5)
- `min`, `max` and `%` return `ComplexNotSupported` for complex numbers instead
  of a wrong value or NaN. (#5)
- The factorial of a complex number returns `ComplexNotSupported`, and that of a
  negative number or a fraction `InvalidFactorial`. Both used to be reported as
  `NumericOverflow`.

### Fixed

- Logarithms with an explicit base, such as `\log_{2}(8)` or `log(8, 2)`, had
  base and argument swapped and returned the inverse value (0.333 instead of 3).
  `log` now takes `[argument, base]`, the order mathlex produces. Code that built
  `log` calls by hand as `[base, argument]` must swap the two. (#2)
- `log2(x)`, `lg(x)` and one-argument `log(x)` from the mathlex parsers now
  compile. `log(x)` is the natural logarithm, as mathlex documents it. (#10)
- `log(x, b)` with a negative argument or base returns the complex value, as `ln`
  does, instead of NaN.
- `eval-cli` reports an array in `subst:` as an error. An empty one crashed the
  tool and a longer one silently used its first value. (#9)
- `ffi::eval_with_iters` returns an error when the callbacks do not match the
  iterator arguments one to one. A missing callback caused a panic. (#7)
- Division by a complex zero and modulo by zero return `DivisionByZero`, as
  division by a real zero does, instead of NaN. This applies to `compile` and to
  evaluation. (#4)
- Deserializing a `CompiledExpr` checks argument counts, argument positions and
  loop indices, and returns an error for damaged data. It used to panic during
  evaluation. The serialized format is unchanged. (#6)
- `asin` and `acos` of large complex numbers return the right value instead of an
  inaccurate one, NaN or infinity. (#16)
- Dividing by a complex number above about 1e154 or below about 1e-154 no longer
  returns 0 or NaN. (#17)
- `sqrt` of a complex number next to the negative real axis keeps its small real
  part accurate. (#19)
- `min` and `max` return NaN when either argument is NaN, instead of the other
  argument. See `docs/complex-numbers.md` for the practice this follows. (#15)
- The factorial of a very large number returns infinity at once instead of looping
  for as long as the number is large.
- The Swift package compiles again, and its tests run in CI. Complex results can
  be decoded in Swift, and errors from Rust always arrive as `MathEvalError`. (#11)
- Using a Swift `EvalHandle` a second time reports "handle already consumed"
  instead of crashing. `shape` and `count` stay valid afterwards. (#8)
- The Swift examples use the JSON format of mathlex 0.4, and the tests run them. (#12)

## [0.2.1] - 2026-05-02

### Fixed

- Replaced `workspace = true` mathlex dependency with explicit version
  pin so `cargo publish` works in standalone CI (non-workspace) contexts.

## [0.2.0] - 2026-05-02

### Breaking Changes

- **mathlex dependency bumped from 0.3 to 0.4.** The upstream `Expression` type
  changed from a flat enum to a struct with `kind: ExprKind` and
  `annotations: AnnotationSet`. All pattern matching and construction sites
  updated accordingly. Consumers that construct `Expression` ASTs manually must
  migrate to the new API (see mathlex v0.4.0 CHANGELOG for the migration guide).

### Changed

- All internal match arms migrated from `Expression::Variant` to
  `match &expr.kind { ExprKind::Variant { .. } }`.
- All AST construction migrated to convenience constructors
  (`Expression::integer()`, `Expression::variable()`, etc.) or
  `ExprKind::Variant { .. }.into()`.

## [0.1.1] - 2026-04-12

### Added

- Two-phase compile/eval architecture: compile once with constants, evaluate many times
- 23 built-in math functions (trig, hyperbolic, exponential, logarithmic, rounding, min/max)
- N-dimensional Cartesian product broadcasting over argument arrays
- Three consumption modes: scalar, eager array (`to_array`), lazy iterator (`iter`)
- Real/complex number support with automatic promotion
- Constant folding at compile time
- Sum and product finite aggregation (sigma/pi notation)
- `serde` feature for serialization of `CompiledExpr` and `NumericResult`
- `parallel` feature for rayon-based parallel broadcasting
- `ffi` feature with Swift FFI bridge (JSON boundary, callback iterators)
- Swift wrapper package with SPM support
- Property-based tests via proptest
- Criterion benchmarks for scalar eval and broadcasting scaling
- GitHub Actions CI (fmt, clippy, test, docs) and release workflow
