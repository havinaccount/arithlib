# Expression syntax

`arithlib` currently supports a deliberately limited arithmetic expression language.

## Supported operators

| Operator | Operation      | Precedence |
|----------|----------------|-----------:|
| `+`      | Addition       |          1 |
| `-`      | Subtraction    |          1 |
| `*`      | Multiplication |          2 |
| `/`      | Division       |          2 |

A higher precedence means that the operator is evaluated before operators with lower precedence.

## Parentheses

Parentheses can be used to group expressions and override the normal precedence rules.

```text
1 + 2 * 3
```

Multiplication is evaluated first, producing `7.0`.

```text
(1 + 2) * 3
```

The parenthesized addition is evaluated first, producing `9.0`.

## Associativity

Binary operators are left-associative.

For example:

```text
20 / 5 / 2
```

is grouped as:

```text
(20 / 5) / 2
```

It evaluates to `2.0`.

## Number arithmetic

Numbers are represented as signed 64-bit floating point numbers (`f64`). The evaluator uses checked arithmetic so that overflow is reported as an error rather than silently wrapping.

Division by zero is an evaluation error and throws `Evaluation(DivisionByZero)`.

### Numeric Precision

All numeric values are evaluated as `f64`.

Integer literals are converted to `f64` during evaluation. Since `f64` cannot
represent every 64-bit integer exactly, integer literals exceeding the exact
integer precision limit (2^53) may lose precision.

Floating-point arithmetic may also introduce rounding errors. Results that
are not finite (infinity or NaN) are rejected as overflow errors.

## Unsupported syntax

The current implementation does not support:

- Unary operators such as a standalone negative sign.
- Variables or named constants.
- Function calls.
- Exponentiation.
- Modulo.
- Implicit multiplication.

These are limitations of the current expression language, not syntax that users should assume will work.

## Example expressions

The following expressions use supported syntax:

| Expression    | Result |
|---------------|-------:|
| `1 + 2`       |  `3.0` |
| `(2 + 3) * 4` | `20.0` |
| `20 / 5 / 2`  |  `2.0` |
| `18 - 6 / 2`  | `15.0` |
| `2 + 3 * 4`   | `14.0` |

Use `calculate` to evaluate an expression and handle its returned `Result`. See [Usage](crate::docs::Usage).
