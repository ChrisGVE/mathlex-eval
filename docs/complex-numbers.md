# Complex numbers in functions made for real ones

Some operations have no single agreed meaning for complex numbers. For these,
mathlex-eval follows the most frequent practice among established mathematics
systems. Where most systems refuse, or where those that accept complex numbers
disagree, it returns an error that names the operation.

A complex number whose imaginary part is exactly zero counts as real.

| Operation | Behaviour | Practice it follows |
| --- | --- | --- |
| `floor`, `ceil` | Applied to the real and imaginary parts separately | Mathematica, MATLAB, Octave, Julia, SymPy and mpmath do this. Python, NumPy and R refuse. |
| `round` | Applied to the real and imaginary parts separately | The same six and NumPy do this. Python refuses. |
| `atan2(y, x)` | `-i ln((x + i y) / sqrt(x² + y²))` | Mathematica, Maple and SymPy use this formula. R also extends the function, with its own rule for choosing the branch. Python, NumPy, Julia, MATLAB and mpmath refuse. No system gives it an unrelated meaning. |
| `min`, `max` | Error | Python, Julia, SymPy, mpmath and R refuse, because complex numbers have no order, and Mathematica gives a definite result only for real numbers. Octave compares magnitudes and NumPy compares real parts first, so those that accept them disagree. |
| `%` | Error | Python, NumPy, Julia, MATLAB and mpmath refuse. Mathematica and Maple accept complex numbers but round the quotient differently. |
| `!` | Error | Defined here for non-negative integers only. |

`atan2` has no value where `x² + y² = 0` with complex arguments, for example
`atan2(2i, 2)`. This is a separate error.

## Errors

| Error | Meaning |
| --- | --- |
| `ComplexNotSupported` | The operation is not defined for complex numbers |
| `SingularPoint` | The function has no value at this point |
| `InvalidFactorial` | The factorial of a negative number or a fraction |

`CompileError` and `EvalError` use the same names, because a constant
expression fails during `compile` and any other during evaluation.

## References

Checked on 2026-12-22. Systems marked "run" were tested directly with
`2.7 - 1.5i` and `1 + 5i`; for the others, the documentation or the source was
read.

- Mathematica:
  [Floor](https://reference.wolfram.com/language/ref/Floor.html),
  [Ceiling](https://reference.wolfram.com/language/ref/Ceiling.html),
  [Round](https://reference.wolfram.com/language/ref/Round.html),
  [ArcTan](https://reference.wolfram.com/language/ref/ArcTan.html),
  [Max](https://reference.wolfram.com/language/ref/Max.html),
  [Mod](https://reference.wolfram.com/language/ref/Mod.html)
- MATLAB:
  [floor](https://www.mathworks.com/help/matlab/ref/double.floor.html),
  [ceil](https://www.mathworks.com/help/matlab/ref/double.ceil.html),
  [round](https://www.mathworks.com/help/matlab/ref/double.round.html),
  [atan2](https://www.mathworks.com/help/matlab/ref/double.atan2.html),
  [mod](https://www.mathworks.com/help/matlab/ref/double.mod.html)
- GNU Octave 11.3:
  [ceil, floor, round, max, min](https://docs.octave.org/latest/Utility-Functions.html)
- Maple:
  [arctan](https://www.maplesoft.com/support/help/maple/view.aspx?path=invtrig),
  [frem](https://www.maplesoft.com/support/help/maple/view.aspx?path=frem)
- R:
  [floor, ceiling](https://stat.ethz.ch/R-manual/R-devel/library/base/html/Round.html),
  [atan2](https://stat.ethz.ch/R-manual/R-devel/library/base/html/Trig.html)
  and [its source](https://github.com/wch/r-source/blob/trunk/src/main/complex.c),
  [max, min](https://stat.ethz.ch/R-manual/R-devel/library/base/html/Extremes.html)
- NumPy 2.5.5 (run):
  [round](https://numpy.org/doc/stable/reference/generated/numpy.round.html),
  [maximum](https://numpy.org/doc/stable/reference/generated/numpy.maximum.html)
- Run: Python 3, Julia 1.13.5, SymPy 1.14.0, mpmath 1.3.0
